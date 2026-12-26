#!/usr/bin/env -S python3 -I
"""The sleeps in Windows' `powercfg /sleepstudy` report: draw, time in the deepest state, what was awake.
SLEEPSTUDY=<report.html> notes/runs/RUN-20261226-sma0sq/run.py   (the report counts µs, the low-power times 100 ns)"""
import hashlib, json, os, pathlib, re
from datetime import datetime
raw = pathlib.Path(os.environ["SLEEPSTUDY"]).read_bytes()
text = raw.decode("utf-8-sig")
start = text.index("{", text.index("var LocalSprData"))
d, _ = json.JSONDecoder().raw_decode(text, start)
out = pathlib.Path(os.environ.get("YAJNA_RUN_DIR", pathlib.Path(__file__).parent)) / "out"
out.mkdir(exist_ok=True)
def when(s): return datetime.fromisoformat(s.replace("Z", "+00:00"))
def vram(x):
    if isinstance(x, dict):
        if x.get("Key") == "Total Size of VRAM (MB)": yield x["Value"]
        x = x.values()
    if isinstance(x, (list, type({}.values()))):
        for y in x: yield from vram(y)
sleeps = []
for s in d["ScenarioInstances"]:
    if s["Type"] != 2: continue          # 2 = Sleep (modern standby); 5 would be Hibernate
    m = {e["Key"]: e["Value"] for e in s["Metadata"]["Values"]}
    secs = (when(s["ExitTimestamp"]) - when(s["EntryTimestamp"])).total_seconds()
    mwh = s["EntryRemainingCapacity"] - s["ExitRemainingCapacity"]
    sleeps.append({"from": s["EntryTimestamp"], "to": s["ExitTimestamp"], "hours": round(secs / 3600, 2),
        "mwh": mwh, "w": round(mwh / 1000 / (secs / 3600), 2), "on_ac": s["OnAc"],
        "hw_deepest_pct": round(10 * int(m["Info.HwLowPowerStateTime"]) / s["Duration"], 1),
        "sw_deepest_pct": round(10 * int(m["Info.SwLowPowerStateTime"]) / s["Duration"], 1),
        "exit": s["ExitReason"], "vram_mb": sorted(set(vram(s["BlockerGroups"]))),
        "awake_longest_s": {b["Name"]: round(b["ActiveTime"] / 1e6, 1) for b in s["TopBlockers"]}})
r = {"report_sha256": hashlib.sha256(raw).hexdigest(), "bios": d["SystemInformation"]["BIOSVersion"],
     "os": d["SystemInformation"]["OSVer"], "sleeps": sleeps}
(out / "result.json").write_text(json.dumps(r, indent=1) + "\n")
print(json.dumps(r, indent=1))
