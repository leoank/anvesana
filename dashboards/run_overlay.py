"""Generates run-overlay.json: a node's metrics with a benchmark run's phases on top. `bench run`
serves the phase on :9479 as anvesana_bench_phase{run, phase} (vmagent job `anvesana-bench`);
the node metrics come from the always-on daemon (job `anvesana`).

    python3 dashboards/run_overlay.py dashboards/run-overlay.json
"""
import json, sys
DS = {"type": "prometheus", "uid": "victoriametrics"}
M = '{machine=~"$machine",job="anvesana"}'
ALL = '{machine=~"$machine",job="anvesana",cpu="all"}'
TOT = '{machine=~"$machine",job="anvesana",kind="total"}'
AV = '{machine=~"$machine",job="anvesana",kind="available"}'
PHASE = 'anvesana_bench_phase{machine=~"$machine",run=~"$run"}'

def ts(title, exprs, unit, x, y, w=12, h=8, maxv=None):
    p = {"type": "timeseries", "title": title, "datasource": DS, "gridPos": {"x": x, "y": y, "w": w, "h": h},
         "fieldConfig": {"defaults": {"unit": unit, "custom": {"lineWidth": 2, "fillOpacity": 0}}, "overrides": []},
         "options": {"legend": {"displayMode": "list", "placement": "bottom"}, "tooltip": {"mode": "multi"}},
         "targets": [{"datasource": DS, "refId": chr(65 + i), "expr": e, "legendFormat": l} for i, (e, l) in enumerate(exprs)]}
    if maxv is not None:
        p["fieldConfig"]["defaults"]["max"] = maxv
    return p

# Every run in the time range, with its first and last scrape; the link opens the run.
span = 'timestamp(max by (machine, run) (anvesana_bench_phase{machine=~"$machine"}))[$__range:15s]'
link = ("/d/anvesana-run-overlay/?var-machine=${__data.fields.machine}&var-run=${__data.fields.run}"
        "&from=${__data.fields.start}&to=${__data.fields.end}")
runs = {
    "type": "table", "title": "Runs in the time range (click a run to open it)", "datasource": DS,
    "gridPos": {"x": 0, "y": 0, "w": 24, "h": 6},
    "targets": [{"datasource": DS, "refId": "A", "expr": f"min_over_time({span}) * 1000", "instant": True, "format": "table"},
                {"datasource": DS, "refId": "B", "expr": f"max_over_time({span}) * 1000 + 15000", "instant": True, "format": "table"}],
    "transformations": [
        {"id": "merge", "options": {}},
        {"id": "organize", "options": {"excludeByName": {"Time": True},
                                       "renameByName": {"Value #A": "start", "Value #B": "end"},
                                       "indexByName": {"machine": 0, "run": 1, "Value #A": 2, "Value #B": 3}}},
    ],
    "fieldConfig": {"defaults": {}, "overrides": [
        {"matcher": {"id": "byName", "options": "run"},
         "properties": [{"id": "links", "value": [{"title": "Open this run", "url": link}]}]},
        {"matcher": {"id": "byRegexp", "options": "start|end"}, "properties": [{"id": "unit", "value": "dateTimeAsLocal"}]},
    ]},
}
phases = {
    "type": "state-timeline", "title": "Phase", "datasource": DS, "gridPos": {"x": 0, "y": 6, "w": 24, "h": 4},
    "fieldConfig": {"defaults": {"custom": {"fillOpacity": 70}}, "overrides": []},
    "options": {"showValue": "never", "mergeValues": True, "legend": {"showLegend": False}},
    "targets": [{"datasource": DS, "refId": "A", "expr": f"max by (phase) ({PHASE})", "legendFormat": "{{phase}}"}],
}
panels = [
    runs,
    phases,
    ts("CPU utilisation", [("anvesana_cpu_utilization_ratio" + ALL, "{{machine}}")], "percentunit", 0, 10, maxv=1),
    ts("CPU clock, nominal", [("avg by (machine) (anvesana_cpu_frequency_hertz" + M + ")", "{{machine}}")], "hertz", 12, 10),
    ts("Hottest temperature", [("anvesana_temperature_max_celsius" + M, "{{machine}}")], "celsius", 0, 18),
    ts("Power: GPU, macOS rails, battery", [("anvesana_gpu_power_watts" + M, "{{machine}} gpu{{gpu}}"),
                                           ("anvesana_power_watts" + M, "{{machine}} {{rail}}"),
                                           ("anvesana_battery_power_watts" + M, "{{machine}} battery")], "watt", 12, 18),
    ts("GPU utilisation", [("anvesana_gpu_utilization_ratio" + M, "{{machine}} gpu{{gpu}}")], "percentunit", 0, 26, maxv=1),
    ts("GPU clocks", [("anvesana_gpu_clock_hertz" + M, "{{machine}} gpu{{gpu}} {{clock}}")], "hertz", 12, 26),
    ts("GPU temperature", [("anvesana_gpu_temperature_celsius" + M, "{{machine}} gpu{{gpu}}")], "celsius", 0, 34),
    ts("Memory used", [("anvesana_memory_bytes" + TOT + " - ignoring(kind) anvesana_memory_bytes" + AV, "{{machine}}")], "bytes", 12, 34),
]
for i, p in enumerate(panels):
    p["id"] = i + 1
var = lambda name, q, all_: {"name": name, "type": "query", "datasource": DS, "query": {"query": q, "refId": name},
                             "definition": q, "includeAll": all_, "multi": True, "refresh": 2,
                             "current": {"text": "All", "value": "$__all"}}
dash = {
    "uid": "anvesana-run-overlay", "title": "anvesana: run overlay", "tags": ["anvesana"], "timezone": "browser",
    "schemaVersion": 39, "version": 1, "refresh": "30s", "time": {"from": "now-3h", "to": "now"},
    "templating": {"list": [var("machine", "label_values(anvesana_info, machine)", True),
                            var("run", 'label_values(anvesana_bench_phase{machine=~"$machine"}, run)', True)]},
    "annotations": {"list": [{"name": "Phases", "datasource": DS, "enable": True, "iconColor": "rgba(0, 211, 255, 1)",
                              "expr": f"max by (run, phase) ({PHASE})", "step": "5s",
                              "titleFormat": "{{phase}}", "textFormat": "{{run}}", "tagKeys": "phase",
                              "useValueForTime": False}]},
    "panels": panels,
}
open(sys.argv[1], "w").write(json.dumps(dash, indent=2) + "\n")
print(len(panels), "panels")
