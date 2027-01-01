#!/usr/bin/env python3
"""EXP-20261230-s6j9t6: store the panel alone at 60 Hz, variable refresh, HDR in GNOME's monitors.xml, so that it starts so.

On curiosity, as the desktop user, from the repo root:
  notes/runs/RUN-20261230-shvs3m/run.py add      keeps the file as it is in monitors.xml.before-anvesana, adds the entry
  notes/runs/RUN-20261230-shvs3m/run.py undo     puts the kept file back
  notes/runs/RUN-20261230-shvs3m/run.py check    what n1x-display-power changed since the entry was added, after logins and wakes
mutter reads the file when a session starts: log out and in after add or undo."""
import os, pathlib, re, shutil, subprocess, sys
import xml.etree.ElementTree as ET

f = pathlib.Path.home() / ".config/monitors.xml"
kept = f.with_name("monitors.xml.before-anvesana")
ENTRY = """  <configuration>
    <layoutmode>logical</layoutmode>
    <logicalmonitor>
      <x>0</x>
      <y>0</y>
      <scale>2</scale>
      <primary>yes</primary>
      <monitor>
        <monitorspec>
          <connector>eDP-1</connector>
          <vendor>SDC</vendor>
          <product>ATNA60HC04-0 </product>
          <serial>0x00000000</serial>
        </monitorspec>
        <mode>
          <width>3840</width>
          <height>2400</height>
          <rate>60.000</rate>
          <ratemode>variable</ratemode>
        </mode>
        <colormode>bt2100</colormode>
      </monitor>
    </logicalmonitor>
  </configuration>
"""


def sets(text):
    """The connectors of each stored configuration."""
    return [sorted(c.text for c in conf.iter("connector")) for conf in ET.fromstring(text).findall("configuration")]


cmd = sys.argv[1] if len(sys.argv) == 2 else ""
if cmd == "add":
    old = f.read_text()
    if ["eDP-1"] in sets(old):
        sys.exit("there is already an entry for the panel alone; nothing changed")
    if kept.exists():
        sys.exit(f"{kept} is there already; nothing changed")
    new = old[:old.rindex("</monitors>")] + ENTRY + "</monitors>\n"
    assert sets(new) == sets(old) + [["eDP-1"]]
    shutil.copy2(f, kept)
    tmp = f.with_suffix(".tmp")
    tmp.write_text(new)
    os.replace(tmp, f)
    print(f"added; the old file is {kept}. Stored now: {sets(new)}")
elif cmd == "undo":
    os.replace(kept, f)
    print(f"put back. Stored now: {sets(f.read_text())}")
elif cmd == "check":
    since = f"--since=@{f.stat().st_mtime:.0f}"
    log = subprocess.run(["journalctl", since, "--no-pager", "-o", "short-iso"], capture_output=True, text=True, check=True).stdout
    keep = re.compile(r"n1x-display-power\[\d+\]: |Refresh rate by power source|PM: suspend exit|(Failed to use stored|monitors.xml)")
    found = [l[:200] for l in log.splitlines() if keep.search(l)]
    print("\n".join(found) or "no login and no wake since the entry was added")
else:
    sys.exit(__doc__)
