"""Measure the laptop speakers with a USB microphone, and fit an EQ from Windows to Linux.

    uv run python scripts/speaker-sweep.py measure OUT_DIR [--sink NODE] [--source NODE]
    uv run python scripts/speaker-sweep.py compare WINDOWS_DIR LINUX_DIR [--bands 8]

`measure` plays an exponential sine sweep (20 Hz - 20 kHz) on the speakers, records it with the
microphone, and deconvolves (Farina) into an impulse response and a 1/6-octave smoothed
magnitude response, written to OUT_DIR/response.tsv with the recordings. It repeats the sweep
(--repeat) and averages. On Linux it plays and records through PipeWire (pw-play / pw-record,
--sink and --source name the nodes); on Windows through `sounddevice` (`uv run --with
sounddevice ...`), with the devices whose names contain --out-name and --in-name.

`compare` takes two measurements made with the same microphone at the same place: the
microphone's and the room's responses are in both and cancel in the difference. Both curves
are aligned on their 500 Hz - 2 kHz level (system volumes differ), and peaking filters are
fitted to the difference (Windows minus Linux) between --fmin and --fmax, each within
+-6 dB, and printed as PipeWire filter-chain `bq_peaking` nodes.
"""
import argparse
import json
import math
import os
import platform
import subprocess
import sys
import tempfile
import time
import wave

import numpy as np

RATE = 48000


def sweep(dur, f1=20.0, f2=20000.0, level_db=-12.0):
    """Exponential sine sweep and its inverse filter (Farina 2000)."""
    t = np.arange(int(dur * RATE)) / RATE
    k = math.log(f2 / f1)
    s = np.sin(2 * math.pi * f1 * dur / k * (np.exp(t * k / dur) - 1))
    fade = int(0.05 * RATE)
    s[:fade] *= np.linspace(0, 1, fade)
    s[-fade:] *= np.linspace(1, 0, fade)
    s *= 10 ** (level_db / 20)
    inv = s[::-1] * np.exp(-t * k / dur)          # -6 dB/oct to undo the sweep's pink energy
    return s, inv


def write_wav(path, x, channels=2):
    data = np.clip(x, -1, 1)
    if channels == 2:
        data = np.stack([data, data], axis=1)
    with wave.open(path, "wb") as w:
        w.setnchannels(channels)
        w.setsampwidth(2)
        w.setframerate(RATE)
        w.writeframes((data * 32767).astype("<i2").tobytes())


def read_wav(path):
    with wave.open(path, "rb") as w:
        n, ch, width, rate = w.getnframes(), w.getnchannels(), w.getsampwidth(), w.getframerate()
        raw = w.readframes(n)
    if rate != RATE:
        sys.exit(f"{path}: {rate} Hz, expected {RATE}")
    dt = {2: "<i2", 4: "<i4"}[width]
    x = np.frombuffer(raw, dtype=dt).astype(float) / (2 ** (8 * width - 1))
    return x.reshape(-1, ch).mean(axis=1)


def play_record_linux(sig, sink, source, workdir, i):
    play, rec = os.path.join(workdir, "sweep.wav"), os.path.join(workdir, f"rec{i}.wav")
    write_wav(play, sig)
    r = subprocess.Popen(["pw-record", "--rate", str(RATE), "--channels", "1", "--format", "s16",
                          *(["--target", source] if source else []), rec])
    time.sleep(1.0)
    subprocess.run(["pw-play", *(["--target", sink] if sink else []), play], check=True)
    time.sleep(1.0)
    r.terminate()
    r.wait()
    return read_wav(rec)


def play_record_windows(sig, out_name, in_name, workdir, i):
    import sounddevice as sd
    def find(name, kind):
        for d, dev in enumerate(sd.query_devices()):
            if name.lower() in dev["name"].lower() and dev[f"max_{kind}_channels"] > 0:
                return d
        sys.exit(f"no {kind} device matching {name!r}: {sd.query_devices()}")
    out_dev, in_dev = find(out_name, "output"), find(in_name, "input")
    pad = np.zeros(int(1.0 * RATE))
    stereo = np.stack([np.concatenate([pad, sig, pad])] * 2, axis=1)
    rec = sd.playrec(stereo, samplerate=RATE, channels=1, device=(in_dev, out_dev), dtype="float32")
    sd.wait()
    write_wav(os.path.join(workdir, f"rec{i}.wav"), rec[:, 0], channels=1)
    return rec[:, 0].astype(float)


def impulse_response(rec, inv):
    n = 1 << int(math.ceil(math.log2(len(rec) + len(inv))))
    ir = np.fft.irfft(np.fft.rfft(rec, n) * np.fft.rfft(inv, n), n)
    peak = int(np.argmax(np.abs(ir)))
    start = max(0, peak - int(0.005 * RATE))
    return ir[start:start + int(0.3 * RATE)]   # 300 ms: the room stays in, and cancels in compare


def smoothed_response(ir, frac=6):
    n = 1 << 16
    spec = np.abs(np.fft.rfft(ir * np.hanning(len(ir) * 2)[len(ir):], n)) + 1e-12
    f = np.fft.rfftfreq(n, 1 / RATE)
    centres = 20 * 2 ** (np.arange(0, 10 * 24 + 1) / 24)      # 1/24-octave points, 20 Hz - 20 kHz
    out = []
    for fc in centres:
        lo, hi = fc * 2 ** (-0.5 / frac), fc * 2 ** (0.5 / frac)
        sel = (f >= lo) & (f <= hi)
        out.append(10 * math.log10(np.mean(spec[sel] ** 2)) if sel.any() else float("nan"))
    return centres, np.array(out)


def measure(a):
    os.makedirs(a.out, exist_ok=True)
    sig, inv = sweep(a.dur, level_db=a.level)
    curves = []
    for i in range(a.repeat):
        if platform.system() == "Windows":
            rec = play_record_windows(sig, a.out_name, a.in_name, a.out, i)
        else:
            rec = play_record_linux(sig, a.sink, a.source, a.out, i)
        peak = 20 * math.log10(np.max(np.abs(rec)) + 1e-12)
        print(f"sweep {i + 1}/{a.repeat}: recording peak {peak:.1f} dBFS")
        if peak > -1:
            print("  the recording clips: lower the microphone gain or the volume")
        f, db = smoothed_response(impulse_response(rec, inv))
        curves.append(db)
        time.sleep(1)
    db = np.mean(curves, axis=0)
    spread = np.max(curves, axis=0) - np.min(curves, axis=0)
    with open(os.path.join(a.out, "response.tsv"), "w") as fh:
        fh.write("# " + json.dumps({"system": platform.system(), "sink": a.sink, "source": a.source,
                                     "level_dbfs": a.level, "dur": a.dur, "repeat": a.repeat,
                                     "time": time.strftime("%Y-%m-%d %H:%M:%S")}) + "\n")
        fh.write("freq_hz\tdb\tspread_db\n")
        for fc, v, s in zip(f, db, spread):
            fh.write(f"{fc:.1f}\t{v:.2f}\t{s:.2f}\n")
    band = (f >= 100) & (f <= 16000)
    print(f"wrote {a.out}/response.tsv; repeat spread 100 Hz-16 kHz: max {np.nanmax(spread[band]):.1f} dB")


def load(d):
    rows = [l.split("\t") for l in open(os.path.join(d, "response.tsv")) if l[0].isdigit()]
    return np.array([float(r[0]) for r in rows]), np.array([float(r[1]) for r in rows])


def peaking_db(f, fc, gain, q):
    """Magnitude in dB of an RBJ peaking biquad at 48 kHz."""
    A, w0 = 10 ** (gain / 40), 2 * math.pi * fc / RATE
    alpha = math.sin(w0) / (2 * q)
    b = [1 + alpha * A, -2 * math.cos(w0), 1 - alpha * A]
    a = [1 + alpha / A, -2 * math.cos(w0), 1 - alpha / A]
    z = np.exp(-1j * 2 * math.pi * f / RATE)
    h = (b[0] + b[1] * z + b[2] * z * z) / (a[0] + a[1] * z + a[2] * z * z)
    return 20 * np.log10(np.abs(h))


def compare(a):
    f, win = load(a.windows)
    f2, lin = load(a.linux)
    assert np.allclose(f, f2)
    ref = (f >= 500) & (f <= 2000)
    diff = (win - np.nanmean(win[ref])) - (lin - np.nanmean(lin[ref]))
    band = (f >= a.fmin) & (f <= a.fmax)
    target = np.where(band, diff, 0.0)
    eq, resid = [], target.copy()
    for _ in range(a.bands):
        i = int(np.argmax(np.abs(np.where(band, resid, 0))))
        if abs(resid[i]) < 1.0:
            break
        best = None
        for q in (0.7, 1.0, 1.4, 2.0, 3.0, 4.5):
            g = float(np.clip(resid[i], -6, 6))
            err = np.nansum((resid - peaking_db(f, f[i], g, q))[band] ** 2)
            if best is None or err < best[0]:
                best = (err, f[i], g, q)
        _, fc, g, q = best
        eq.append((fc, g, q))
        resid = resid - peaking_db(f, fc, g, q)
    print("freq_hz\twindows-linux_db\tafter_eq_db")
    for fc in (50, 80, 120, 200, 300, 500, 800, 1000, 2000, 3000, 5000, 8000, 12000, 16000):
        i = int(np.argmin(np.abs(f - fc)))
        print(f"{fc}\t{diff[i]:+.1f}\t{(diff - (target - resid))[i]:+.1f}")
    print(f"\nrms difference {a.fmin:.0f}-{a.fmax:.0f} Hz: {math.sqrt(np.nanmean(target[band] ** 2)):.1f} dB "
          f"-> {math.sqrt(np.nanmean(resid[band] ** 2)):.1f} dB with {len(eq)} filters\n")
    nodes = [{"type": "builtin", "label": "bq_peaking", "name": f"eq{k + 1}",
              "control": {"Freq": round(fc, 1), "Q": q, "Gain": round(g, 2)}}
             for k, (fc, g, q) in enumerate(eq)]
    print(json.dumps(nodes, indent=1))


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = p.add_subparsers(dest="cmd", required=True)
    m = sub.add_parser("measure")
    m.add_argument("out")
    m.add_argument("--sink", help="PipeWire node to play on (Linux)")
    m.add_argument("--source", help="PipeWire node to record from (Linux)")
    m.add_argument("--out-name", default="Speakers", help="output device name part (Windows)")
    m.add_argument("--in-name", default="Yeti", help="input device name part (Windows)")
    m.add_argument("--dur", type=float, default=8.0)
    m.add_argument("--level", type=float, default=-12.0, help="sweep level, dBFS")
    m.add_argument("--repeat", type=int, default=3)
    c = sub.add_parser("compare")
    c.add_argument("windows")
    c.add_argument("linux")
    c.add_argument("--bands", type=int, default=8)
    c.add_argument("--fmin", type=float, default=150.0)
    c.add_argument("--fmax", type=float, default=16000.0)
    a = p.parse_args()
    measure(a) if a.cmd == "measure" else compare(a)


if __name__ == "__main__":
    main()
