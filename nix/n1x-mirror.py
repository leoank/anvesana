#!/usr/bin/env python3
"""n1x-mirror: show one monitor's picture full-screen on another.

GNOME mirrors only monitors that share a mode, and on nvidia-drm the N1X panel offers only its
native 3840x2400, so Settings refuses ("hardware limitation", EXP-20261203-hmds0e). This takes
the panel from the ScreenCast portal (GNOME's only capture path; wl-mirror's protocols are not
offered) over PipeWire and draws it, scaled to fit, on the other monitor (EXP-20261203-hq07fn).

The first start asks which screen to share; the portal's restore token, kept in
$XDG_STATE_HOME/n1x-mirror, skips that question later. Esc or q closes the window.
"""
import argparse
import json
import os
import random
import statistics
import sys
import time

import gi

gi.require_version("Gdk", "4.0")
gi.require_version("Gst", "1.0")
gi.require_version("Gtk", "4.0")
from gi.repository import Gdk, Gio, GLib, Gst, Gtk  # noqa: E402

PORTAL = "org.freedesktop.portal.Desktop"
PORTAL_PATH = "/org/freedesktop/portal/desktop"
STATE = os.path.join(os.environ.get("XDG_STATE_HOME") or os.path.expanduser("~/.local/state"), "n1x-mirror")
TOKEN_FILE = os.path.join(STATE, "restore-token")


def log(*a):
    print("n1x-mirror:", *a, file=sys.stderr, flush=True)


class Mirror:
    def __init__(self, app, args):
        self.app, self.args = app, args
        self.bus = Gio.bus_get_sync(Gio.BusType.SESSION)
        self.sender = self.bus.get_unique_name()[1:].replace(".", "_")
        self.cast = Gio.DBusProxy.new_sync(self.bus, 0, None, PORTAL, PORTAL_PATH,
                                           "org.freedesktop.portal.ScreenCast", None)
        self.session = None
        self.pipeline = None
        self.frames = 0
        self.samples = []          # frames per second, one per stats interval
        self.cpu = []              # % of one core, one per stats interval
        self.caps = None
        self.result = {}

    # The portal answers each call with a Response signal on a request object named by our token.
    def request(self, method, params_fn, on_done):
        token = "n1xmirror%d" % random.randrange(1 << 30)
        path = "%s/request/%s/%s" % (PORTAL_PATH, self.sender, token)
        sub = []

        def on_response(conn, _sender, _path, _iface, _signal, params):
            conn.signal_unsubscribe(sub[0])
            code, results = params.unpack()
            if code != 0:
                log("%s: %s" % (method, "cancelled" if code == 1 else "failed (%d)" % code))
                self.app.quit()
                return
            on_done(results)

        sub.append(self.bus.signal_subscribe(PORTAL, "org.freedesktop.portal.Request", "Response",
                                             path, None, Gio.DBusSignalFlags.NO_MATCH_RULE, on_response))
        self.cast.call_sync(method, params_fn(GLib.Variant("s", token)), Gio.DBusCallFlags.NONE, -1, None)

    def start(self):
        self.request("CreateSession", lambda t: GLib.Variant("(a{sv})", ({
            "handle_token": t, "session_handle_token": GLib.Variant("s", "n1xmirror")},)),
            self.on_session)

    def on_session(self, results):
        self.session = results["session_handle"]
        self.bus.signal_subscribe(PORTAL, "org.freedesktop.portal.Session", "Closed", self.session,
                                  None, Gio.DBusSignalFlags.NONE, lambda *_: (log("session closed"), self.app.quit()))
        modes = self.cast.get_cached_property("AvailableCursorModes")
        cursor = 2 if modes is not None and modes.unpack() & 2 else 1     # 2 embedded, 1 hidden
        opts = {"types": GLib.Variant("u", 1), "multiple": GLib.Variant("b", False),
                "cursor_mode": GLib.Variant("u", cursor), "persist_mode": GLib.Variant("u", 2)}
        token = None
        if not self.args.ask:
            try:
                token = open(TOKEN_FILE).read().strip() or None
            except OSError:
                pass
        if token:
            opts["restore_token"] = GLib.Variant("s", token)
        self.result["restore_token_used"] = bool(token)

        def params(t):
            return GLib.Variant("(oa{sv})", (self.session, dict(opts, handle_token=t)))
        self.request("SelectSources", params, self.on_selected)

    def on_selected(self, _results):
        self.t_start = time.monotonic()
        self.request("Start", lambda t: GLib.Variant("(osa{sv})", (self.session, "", {"handle_token": t})),
                     self.on_started)

    def on_started(self, results):
        # A restored session answers at once; a picker waits for the person.
        self.result["start_response_s"] = round(time.monotonic() - self.t_start, 2)
        token = results.get("restore_token")
        self.result["restore_token_returned"] = bool(token)
        if token:
            os.makedirs(STATE, exist_ok=True)
            with open(TOKEN_FILE, "w") as f:
                f.write(token)
        node = results["streams"][0][0]
        ret, fds = self.cast.call_with_unix_fd_list_sync(
            "OpenPipeWireRemote", GLib.Variant("(oa{sv})", (self.session, {})),
            Gio.DBusCallFlags.NONE, -1, None, None)
        self.play(fds.get(ret.unpack()[0]), node)

    def play(self, fd, node):
        conv = "videoconvert ! " if self.args.convert else ""
        desc = ("pipewiresrc fd=%d path=%d do-timestamp=true keepalive-time=1000 ! "
                "queue max-size-buffers=2 leaky=downstream ! %sgtk4paintablesink name=sink sync=false"
                % (fd, node, conv))
        log(desc)
        self.pipeline = Gst.parse_launch(desc)
        sink = self.pipeline.get_by_name("sink")
        self.window(sink.get_property("paintable"))
        pad = sink.get_static_pad("sink")
        pad.add_probe(Gst.PadProbeType.BUFFER, self.on_buffer)
        bus = self.pipeline.get_bus()
        bus.add_signal_watch()
        bus.connect("message::error", self.on_error)
        self.pipeline.set_state(Gst.State.PLAYING)
        if self.args.stats:
            self.t_last, self.cpu_last = time.monotonic(), self.cpu_time()
            GLib.timeout_add_seconds(5, self.report)
        if self.args.duration:
            GLib.timeout_add_seconds(self.args.duration, self.finish)

    def window(self, paintable):
        win = Gtk.ApplicationWindow(application=self.app, title="n1x-mirror")
        pic = Gtk.Picture.new_for_paintable(paintable)
        pic.set_content_fit(Gtk.ContentFit.CONTAIN)
        css = Gtk.CssProvider()
        css.load_from_string("window { background: black; }")
        Gtk.StyleContext.add_provider_for_display(Gdk.Display.get_default(), css,
                                                  Gtk.STYLE_PROVIDER_PRIORITY_APPLICATION)
        win.set_child(pic)
        keys = Gtk.EventControllerKey()
        keys.connect("key-pressed", lambda _c, key, _code, _state:
                     self.app.quit() if key in (Gdk.KEY_Escape, Gdk.KEY_q) else None)
        win.add_controller(keys)
        target = self.monitor()
        if target is not None:
            log("full screen on", target.get_connector())
            win.fullscreen_on_monitor(target)
        win.present()

    def monitor(self):
        """--output's monitor, else the first that is not the built-in panel."""
        mons = Gdk.Display.get_default().get_monitors()
        found = [mons.get_item(i) for i in range(mons.get_n_items())]
        for m in found:
            c = m.get_connector() or ""
            if (self.args.output and c == self.args.output) or (not self.args.output and not c.startswith("eDP")):
                return m
        log("no monitor %s; windowed" % (self.args.output or "besides the panel"))
        return None

    def on_buffer(self, pad, _info):
        self.frames += 1
        if self.caps is None:
            caps = pad.get_current_caps()
            self.caps = caps.to_string() if caps else None
        return Gst.PadProbeReturn.OK

    @staticmethod
    def cpu_time():
        with open("/proc/self/stat") as f:
            fields = f.read().rsplit(")", 1)[1].split()
        return (int(fields[11]) + int(fields[12])) / os.sysconf("SC_CLK_TCK")    # utime + stime

    def report(self):
        now, cpu = time.monotonic(), self.cpu_time()
        dt = now - self.t_last
        fps, pct = self.frames / dt, 100 * (cpu - self.cpu_last) / dt
        self.samples.append(fps)
        self.cpu.append(pct)
        log("%.1f fps, cpu %.0f%% of a core, caps %s" % (fps, pct, self.caps))
        self.frames, self.t_last, self.cpu_last = 0, now, cpu
        return True

    def finish(self):
        if self.samples:
            self.result.update({
                "fps_median": round(statistics.median(self.samples), 1),
                "fps_min": round(min(self.samples), 1),
                "cpu_pct_mean": round(statistics.mean(self.cpu), 1),
                "dmabuf": bool(self.caps and "memory:DMABuf" in self.caps),
                "convert": self.args.convert,
                "caps": self.caps,
            })
        print("===RESULT=== " + json.dumps(self.result), flush=True)
        self.app.quit()
        return False

    def on_error(self, _bus, msg):
        err, dbg = msg.parse_error()
        log("GStreamer: %s (%s)" % (err.message, dbg))
        self.result["error"] = err.message
        self.finish()

    def stop(self):
        if self.pipeline:
            self.pipeline.set_state(Gst.State.NULL)


def main():
    ap = argparse.ArgumentParser(prog="n1x-mirror", description=__doc__.split("\n\n")[0])
    ap.add_argument("--output", help="connector to fill (default: the first monitor that is not eDP)")
    ap.add_argument("--ask", action="store_true", help="ignore the saved choice and ask which screen")
    ap.add_argument("--convert", action="store_true", help="put videoconvert before the sink")
    ap.add_argument("--stats", action="store_true", help="log frames per second and CPU every 5 s")
    ap.add_argument("--duration", type=int, help="stop after this many seconds and print ===RESULT===")
    args = ap.parse_args()
    Gst.init(None)
    app = Gtk.Application(application_id="org.leoank.N1xMirror", flags=Gio.ApplicationFlags.NON_UNIQUE)
    mirror = Mirror(app, args)
    app.connect("activate", lambda _a: (app.hold(), mirror.start()))
    app.connect("shutdown", lambda _a: mirror.stop())
    sys.exit(app.run([sys.argv[0]]))


if __name__ == "__main__":
    main()
