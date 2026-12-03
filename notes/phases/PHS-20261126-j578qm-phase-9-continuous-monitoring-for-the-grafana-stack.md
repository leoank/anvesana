---
id: PHS-20261126-j578qm
type: phase
schema_version: 1
title: Phase 9 Continuous monitoring for the Grafana stack
project: PRJ-0001
status: done
since: null               # the commit it started at: yajna phase start
until: 0393ee01ab2ae9faf1a8a0461845fbbaa7986a48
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
- [x] Sensor sources an unprivileged daemon can read on curiosity (Linux) and rogue (macOS) ([[EXP-20261127-jtq8tp]], draft positive: every column without root; IOReport power within 2-6 % of powermetrics; the macOS cluster clock is nominal and the Apple GPU clock unmapped)
- [x] Samplers ported from `hw/telemetry.py` with the same columns (`anvesana-monitor`: Linux sysfs and /proc, NVML by dlopen, macOS Mach, IOKit power sources and HID temperatures)
- [x] Daemon with `/metrics`; per-run CSV mode for `bench run` (the Rust logger matches `hw/monitor.py`, [[EXP-20261202-rff1ca]]; `bench run` uses it where built and records which logger in run.json)
- [x] NixOS and nix-darwin modules (`nixosModules`/`darwinModules.anvesana-monitor`; checked in neusis's tests)
- [x] Metrics store and Grafana on ghost001, keep-list to Grafana Cloud (neusis ADR-0026; `neusis/monitoring` merged in neusis b8b8382, secrets set, the Grafana Cloud stack as terranix, keep-list fixed to include `anvesana_info` in 873e226; ghost001 deployed and forwarding to Grafana Cloud)
- [x] Dashboards: node health (`dashboards/node-health.json`), run overlay (`dashboards/run-overlay.json`: `bench run` serves the phase on :9479, scraped as job `anvesana-bench`; queries checked on a local VictoriaMetrics)

## Notes
Planned by [[AGS-20261126-hz9x7z]]; work starts after phase 8's first records.
