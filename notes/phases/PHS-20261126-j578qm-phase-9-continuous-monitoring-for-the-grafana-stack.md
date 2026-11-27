---
id: PHS-20261126-j578qm
type: phase
schema_version: 1
title: Phase 9 Continuous monitoring for the Grafana stack
project: PRJ-0001
status: planned           # planned | active | done | abandoned
since: null               # the commit it started at: yajna phase start
until: null               # the commit it finished at: yajna phase done
created: 2026-11-26
author: agent:claude-anvesana-cpu-microarchitecture
tags: [monitoring, grafana, prometheus]
---

## Goal
`hw/monitor.py` becomes `anvesana monitor` (crate `anvesana-monitor`): a long-running node
daemon that samples power, clocks, temperatures, utilisation and GPU state, exposes them in
the Prometheus exposition format for Prometheus, VictoriaMetrics or Grafana Alloy to scrape,
and still writes per-run `telemetry.csv`. A NixOS and nix-darwin module runs it; Grafana
dashboards live in the repo. Neusis runs no metrics stack yet, so the scraping side is part
of the phase. Checked by a dashboard showing curiosity and rogue live.

## Progress
One item per piece of work, ticked when it lands; add items as the plan grows and keep the
done ones. The project page's *Progress* lists this phase on one line.
- [x] Decision: Prometheus exposition, daemon in Rust (ADR-0022); VictoriaMetrics + vmagent + Grafana on ghost001, keep-list to Grafana Cloud (ADR-0028)
- [ ] Sensor sources an unprivileged daemon can read on curiosity (Linux) and rogue (macOS) ([[EXP-20261127-jtq8tp]]; open: macOS power and clocks via IOReport, NVML after curiosity's reboot)
- [x] Samplers ported from `hw/telemetry.py` with the same columns (`anvesana-monitor`: Linux sysfs and /proc, NVML by dlopen, macOS Mach, IOKit power sources and HID temperatures)
- [ ] Daemon with `/metrics`; per-run CSV mode for `bench run` (daemon and `--csv` done; `bench run` still calls `hw/monitor.py`)
- [x] NixOS and nix-darwin modules (`nixosModules`/`darwinModules.anvesana-monitor`; checked in neusis's tests)
- [ ] Metrics store and Grafana on ghost001, keep-list to Grafana Cloud (neusis branch `neusis/monitoring`, neusis ADR-0024: features and tests done; waits for this branch's merge, the `anvesana` input update and the author's `grafanaAdminPassword` and `grafanaCloudPrometheusToken` secrets)
- [ ] Dashboards: node health (`dashboards/node-health.json`, done), run overlay

## Notes
Planned by [[AGS-20261126-hz9x7z]]; work starts after phase 8's first records.
