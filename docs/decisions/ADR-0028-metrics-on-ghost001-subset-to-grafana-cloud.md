# ADR-0028: Metrics are kept on ghost001; a short list is forwarded to Grafana Cloud

Status: accepted (pending review in REV-20261127-jt9j87)
Date: 2026-11-27
Rests on: the author's choice on 2026-11-27; ADR-0022

## Context
`anvesana monitor` serves `/metrics` on every node (ADR-0022). The author wants:
- most metrics kept on their own infrastructure;
- the important ones also reachable from outside it.

Neusis once ran Grafana Alloy pushing to Grafana Cloud's hosted Prometheus
(`old_modules/modules/nixos/monitoring.nix`). Nothing runs today.

Alternatives considered:
- **Grafana Cloud only.** Every sample leaves the fleet, and the free tier limits series.
- **ghost001 only.** Nothing is visible when the tailnet or ghost001 is down.
- **Alloy on every node.** One more agent per node, for what one scraper can do.

## Decision
On ghost001 (neusis):
- **vmagent** scrapes every node's `anvesana monitor` over the tailnet.
- vmagent remote-writes **everything** to **VictoriaMetrics** on ghost001.
- vmagent also remote-writes a **keep-list** to **Grafana Cloud**, filtered per destination.
  - The keep-list: node up, SoC and CPU temperature, CPU clock, package or GPU power, GPU
    temperature and clock-throttle state, AC state.
  - It lives in neusis next to the vmagent config; the author edits it.
  - The Grafana Cloud credentials are an agenix secret the author creates.
- **Grafana** on ghost001 reads VictoriaMetrics. The dashboards are JSON in this repo
  (`dashboards/`), provisioned by the neusis module.

## Consequences
- One scraper, two stores. The Cloud series count stays small and is chosen explicitly.
- ghost001 must reach every node on the tailnet. A node that is off shows as down; its
  samples are not backfilled.
- Changes on the neusis side are rebuilt by the author (`nixos-rebuild` / comin).
