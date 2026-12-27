#!/usr/bin/env -S python3 -I
"""RUN-20261226-taxddh for EXP-20261226-taxbtq: curiosity's parts, tried one by one. It asks; you answer y, n or s (skip).

  notes/runs/RUN-20261226-taxddh/run.py            all of them, ~15 min, in an ordinary terminal in GNOME
  notes/runs/RUN-20261226-taxddh/run.py hdmi mic   only these (to repeat one)

Wanted: headphones or a headset with a 3.5 mm plug, an HDMI screen and cable. No sudo.
Your voice is recorded to memory, played back and deleted; only its loudness is kept.
"""
import array, glob, json, math, os, pathlib, subprocess, sys, tempfile, time, wave

OUT = pathlib.Path(os.environ.get("YAJNA_RUN_DIR", pathlib.Path(__file__).resolve().parent)) / "out"
RATE = 48000

def sh(*a):
    return subprocess.run(a, capture_output=True, text=True).stdout.strip()
def ask(q):
    while True:
        a = input(f"  {q} [y/n/s] ").strip().lower()[:1]
        if a in ("y", "n", "s"):
            return {"y": "yes", "n": "no", "s": "skipped"}[a]
def go(text):
    input(f"  {text}, then press Enter ")
def node(which):
    for l in sh("wpctl", "inspect", which).splitlines():
        if "node.description" in l:
            return l.split('"')[1]
    return "none"
def tone(path):          # 1 s left, a pause, 1 s right, quiet enough for headphones
    a = array.array("h")
    for left in (True, False):
        for i in range(RATE):
            v = int(2500 * math.sin(2 * math.pi * 440 * i / RATE))
            a.extend((v, 0) if left else (0, v))
        a.extend([0] * RATE)
    with wave.open(path, "wb") as w:
        w.setnchannels(2); w.setsampwidth(2); w.setframerate(RATE); w.writeframes(a.tobytes())
def record(path, secs, *extra):
    p = subprocess.Popen(["pw-record", "--rate", str(RATE), "--channels", "1", "--format", "s16", *extra, path])
    time.sleep(secs); p.send_signal(2); p.wait()
def level(path):         # loudest 50 ms, in dB below full scale
    with wave.open(path) as w:
        a = array.array("h", w.readframes(w.getnframes()))
    n = RATE // 20
    best = max((math.sqrt(sum(x * x for x in a[i:i + n]) / n) for i in range(0, len(a) - n + 1, n)), default=0)
    return round(20 * math.log10(best / 32768), 1) if best else None
def play(path):
    subprocess.run(["pw-play", path])
def voice(tmp):
    r = {"source": node("@DEFAULT_AUDIO_SOURCE@")}
    print(f"  microphone: {r['source']}")
    go("Get ready to talk normally for 5 seconds")
    f = f"{tmp}/voice.wav"; print("  talk now"); record(f, 5); r["loudest_db"] = level(f)
    print(f"  loudest: {r['loudest_db']} dB; playing it back"); play(f); os.remove(f)
    r["voice_clear"] = ask("Did you hear yourself clearly?")
    return r
def sound(tmp):
    r = {"sink": node("@DEFAULT_AUDIO_SINK@")}
    print(f"  output: {r['sink']}")
    f = f"{tmp}/tone.wav"; tone(f); play(f)
    r["left_then_right"] = ask("A tone on the left, then on the right, from the device named here?")
    return r

def keylight(tmp):
    go("Press Fn + F8 a few times")
    return {"works": ask("Did the keyboard light change?")}
def camera(tmp):
    print("  The camera app opens (cover open, if there is one). Close it when you have looked.")
    subprocess.run(["snapshot"], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    return {"live_picture": ask("Did you see a smooth live picture?"), "colours_ok": ask("Colours and brightness normal?")}
def mic(tmp):
    return voice(tmp)
def headphones(tmp):
    go("Plug the headphones in and put them on; choose them if GNOME asks")
    r = sound(tmp)
    if ask("Do they have a microphone?") == "yes":
        r["headset_mic"] = voice(tmp)
    go("Unplug them")
    time.sleep(2); r["after_unplug"] = sound(tmp)
    return r
def hdmi(tmp):
    go("Connect the HDMI screen and turn it on")
    c = glob.glob("/sys/class/drm/card*-HDMI-A-1")[0]
    for _ in range(20):
        if open(f"{c}/status").read().strip() == "connected": break
        time.sleep(1)
    r = {"status": open(f"{c}/status").read().strip(), "modes": open(f"{c}/modes").read().split()[:5]}
    print(f"  {r['status']}, {r['modes']}")
    if r["status"] == "connected":
        r["picture"] = ask("Is the desktop extended to it, with a steady picture?")
        if ask("Has it speakers? If so choose it as output in GNOME's sound menu first") == "yes":
            r["sound"] = sound(tmp)
        go("Unplug it"); r["back_to_laptop"] = ask("Are all windows back on the laptop's screen?")
    return r
def tablet(tmp):
    print("  Fold the screen right round into a tablet, turn it to portrait, then back to a laptop.")
    return {"rotates": ask("Did the picture turn with it?"), "keys_off": ask("Were keyboard and touchpad off while folded?"),
            "keys_back": ask("Do both work again now?")}
def tablet_after_sleep(tmp):
    go("Now the same after a sleep. It suspends when you press Enter; wait 20 s, wake it and log in. Ready")
    n = lambda: int(open("/sys/power/suspend_stats/success").read())
    a = n(); subprocess.run(["systemctl", "suspend"]); time.sleep(15)
    r = {"slept": n() - a}; print(f"  sleeps completed: {r['slept']}")
    go("When you are logged in again")
    r["slept"] = n() - a
    return r | tablet(tmp)

ITEMS = {"keylight": keylight, "camera": camera, "mic": mic, "headphones": headphones, "hdmi": hdmi,
         "tablet": tablet, "tablet-after-sleep": tablet_after_sleep}
if __name__ == "__main__":
    names = sys.argv[1:] or list(ITEMS)
    if bad := [n for n in names if n not in ITEMS]:
        sys.exit(f"unknown: {bad}; choose from {list(ITEMS)}")
    OUT.mkdir(exist_ok=True); f = OUT / "result.json"
    res = json.loads(f.read_text()) if f.exists() else {}
    with tempfile.TemporaryDirectory(dir="/dev/shm") as tmp:
        for i, n in enumerate(names, 1):
            print(f"\n[{i}/{len(names)}] {n}")
            if ask("Test this now?") != "yes":
                res.setdefault(n, {"result": "skipped"})
            else:
                res[n] = ITEMS[n](tmp)
                if note := input("  Anything odd? (Enter for no) ").strip(): res[n]["note"] = note
            f.write_text(json.dumps(res, indent=1) + "\n")     # after each, so nothing is lost
    print(f"\nDone. Saved in {f}")
