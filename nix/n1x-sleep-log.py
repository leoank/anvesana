"""Record what each sleep did on an N1X laptop (EXP-20261230-rfxeyn): `before` and `after`, from n1x-sleep-log.service.

A good sleep enters the chip's deepest state once and draws about 0.3 W; a bad one leaves it twice a second at
15-20 W. Read them with: journalctl -t n1x-sleep-log. The kernel's own messages, switched on here, give the power
state each PCI device was put in (journalctl -k -g 'PCI PM|PM: ').
"""
import json
import pathlib
import subprocess
import sys
import time

SYS = pathlib.Path("/sys")
DEBUG = SYS / "kernel/debug"
DEEP = DEBUG / "pm_genpd/ACPI0010:65536/idle_states"  # the system idle state
BAT = SYS / "class/power_supply/BAT0"
STATE = pathlib.Path("/run/n1x-sleep-log.json")


def read(path):
    try:
        return path.read_text().strip()
    except OSError:
        return "-"


def deep():
    """Entries during suspend-to-idle: the last column of the state's line."""
    return sum(int(line.split()[-1]) for line in read(DEEP).splitlines() if line.startswith("S0"))


def interrupts():
    """Total per interrupt since boot, by number and name."""
    lines = pathlib.Path("/proc/interrupts").read_text().splitlines()
    cpus, res = len(lines[0].split()), {}
    for line in lines[1:]:
        f = line.split()
        counts = [int(x) for x in f[1:1 + cpus] if x.isdigit()]
        res[f"{f[0]} {' '.join(f[1 + len(counts):])}"] = sum(counts)
    return res


def pci():
    """Each PCI device's power state, and its link's L1, L1.1 and L1.2 settings where it has them."""
    res = []
    for d in sorted((SYS / "bus/pci/devices").iterdir()):
        link = "".join(read(d / "link" / f) for f in ("l1_aspm", "l1_1_pcipm", "l1_2_pcipm") if (d / "link" / f).exists())
        res.append(f"{d.name}={read(d / 'power_state')}{'/' + link if link else ''}")
    return " ".join(res)


def slept():
    """Seconds asleep since boot: the boot clock counts them, the monotonic one does not."""
    return time.clock_gettime(time.CLOCK_BOOTTIME) - time.clock_gettime(time.CLOCK_MONOTONIC)


def snapshot():
    return {"slept": slept(), "deep": deep(), "uAh": int(read(BAT / "charge_now")),
            "uV": int(read(BAT / "voltage_now")), "irq": interrupts()}


if sys.argv[1] == "before":
    (SYS / "power/pm_debug_messages").write_text("1")
    (DEBUG / "dynamic_debug/control").write_text("file drivers/pci/pci-driver.c +p")
    usb = " ".join(f"{read(d.parent / 'idVendor')}:{read(d.parent / 'idProduct')}={read(d.parent / 'power/runtime_status')}"
                   for d in sorted(SYS.glob("bus/usb/devices/*-*/idVendor")))
    print(f"before: battery {read(BAT / 'capacity')} % {read(BAT / 'status')}; pci {pci()}; usb {usb}", flush=True)
    STATE.write_text(json.dumps(snapshot()))
    subprocess.run(["journalctl", "--sync"], check=True)  # so that a failed wake leaves this on disk
else:
    b, a = json.loads(STATE.read_text()), snapshot()
    secs, entries = a["slept"] - b["slept"], a["deep"] - b["deep"]
    watts = (b["uAh"] - a["uAh"]) / 1e6 * (a["uV"] + b["uV"]) / 2e6 / (secs / 3600) if secs > 0 else 0
    irqs = sorted(((n - b["irq"].get(k, 0), k) for k, n in a["irq"].items()), reverse=True)[:12]
    bad = entries > 20 + secs / 60
    print(f"{'<4>BAD SLEEP, ' if bad else ''}after: asleep {secs:.0f} s, deepest state entered {entries} times, "
          f"{watts:.2f} W from the battery ({(b['uAh'] - a['uAh']) / 1000:.0f} mAh), woken by IRQ {read(SYS / 'power/pm_wakeup_irq')}; "
          f"pci {pci()}; interrupts {', '.join(f'{n} {k}' for n, k in irqs if n > 0)}", flush=True)
