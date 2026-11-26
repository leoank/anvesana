# ADR-0022: The monitoring daemon exposes its samples in the Prometheus exposition format

Status: proposed
Date: 2026-11-26

## Context
Phase 9 turns the per-run telemetry logger (`hw/monitor.py`) into a daemon on every node, and
the author wants it to fit the existing monitoring ecosystem (Grafana). Neusis runs no metrics
stack yet. Prometheus, VictoriaMetrics and Grafana Alloy all scrape the Prometheus text
format; OpenTelemetry collectors accept it too.

Alternatives considered:
- **OTLP push.** Needs a collector address on every node, and the daemon would buffer when it is down.
- **Writing to InfluxDB or VictoriaMetrics directly.** Ties nodes to one store.
- **Files only.** No live dashboards.

## Decision
Proposed: `anvesana monitor` serves `/metrics` (Prometheus text format) on a configurable
address, with labels for machine, core type and GPU. It keeps writing `telemetry.csv` during
benchmark runs. The store and Grafana are chosen when phase 9 starts.

## Consequences
- Any Prometheus-compatible stack works, and a scrape failure loses samples instead of
  filling a buffer.
- High-rate sampling during runs stays in the CSV; the scrape interval limits the live view.
