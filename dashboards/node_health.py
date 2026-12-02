import json, sys
DS = {"type": "prometheus", "uid": "victoriametrics"}
M = '{machine=~"$machine"}'
ALL = '{machine=~"$machine",cpu="all"}'
UP = '{machine=~"$machine",job="anvesana"}'
TOT = '{machine=~"$machine",kind="total"}'
AV = '{machine=~"$machine",kind="available"}'

def ts(title, exprs, unit, x, y, w=12, h=8, maxv=None):
    p = {"type": "timeseries", "title": title, "datasource": DS, "gridPos": {"x": x, "y": y, "w": w, "h": h},
         "fieldConfig": {"defaults": {"unit": unit, "custom": {"lineWidth": 2, "fillOpacity": 0}}, "overrides": []},
         "options": {"legend": {"displayMode": "list", "placement": "bottom"}, "tooltip": {"mode": "multi"}},
         "targets": [{"datasource": DS, "refId": chr(65 + i), "expr": e, "legendFormat": l} for i, (e, l) in enumerate(exprs)]}
    if maxv is not None:
        p["fieldConfig"]["defaults"]["max"] = maxv
    return p

def stat(title, expr, unit, x, y, w=4, h=4):
    return {"type": "stat", "title": title, "datasource": DS, "gridPos": {"x": x, "y": y, "w": w, "h": h},
            "fieldConfig": {"defaults": {"unit": unit}, "overrides": []},
            "options": {"reduceOptions": {"calcs": ["lastNotNull"]}, "textMode": "value_and_name", "colorMode": "none"},
            "targets": [{"datasource": DS, "refId": "A", "expr": expr, "legendFormat": "{{machine}}"}]}

panels = [
    stat("Up", "up" + UP, "none", 0, 0),
    stat("On AC", "anvesana_ac_online" + M, "bool_on_off", 4, 0),
    stat("Hottest sensor", "anvesana_temperature_max_celsius" + M, "celsius", 8, 0),
    stat("CPU busy", "anvesana_cpu_utilization_ratio" + ALL, "percentunit", 12, 0),
    stat("GPU power", "sum by (machine) (anvesana_gpu_power_watts" + M + ")", "watt", 16, 0),
    stat("NVML up", "anvesana_nvml_up" + M, "bool_yes_no", 20, 0),
    ts("CPU utilisation", [("anvesana_cpu_utilization_ratio" + ALL, "{{machine}}")], "percentunit", 0, 4, maxv=1),
    ts("CPU clock, nominal (mean over CPUs; macOS over clusters)", [("avg by (machine) (anvesana_cpu_frequency_hertz" + M + ")", "{{machine}}")], "hertz", 12, 4),
    ts("Hottest temperature", [("anvesana_temperature_max_celsius" + M, "{{machine}}")], "celsius", 0, 12),
    ts("Temperatures (every sensor)", [("anvesana_temperature_celsius" + M, "{{machine}} {{sensor}}")], "celsius", 12, 12),
    ts("Memory used", [("anvesana_memory_bytes" + TOT + " - ignoring(kind) anvesana_memory_bytes" + AV, "{{machine}}")], "bytes", 0, 20),
    ts("Battery power and charge", [("anvesana_battery_power_watts" + M, "{{machine}} W"), ("anvesana_battery_capacity_ratio" + M + " * 100", "{{machine}} %")], "short", 12, 20),
    ts("GPU utilisation", [("anvesana_gpu_utilization_ratio" + M, "{{machine}} gpu{{gpu}}")], "percentunit", 0, 28, maxv=1),
    ts("GPU power", [("anvesana_gpu_power_watts" + M, "{{machine}} gpu{{gpu}}")], "watt", 12, 28),
    ts("GPU temperature", [("anvesana_gpu_temperature_celsius" + M, "{{machine}} gpu{{gpu}}")], "celsius", 0, 36),
    ts("GPU clocks", [("anvesana_gpu_clock_hertz" + M, "{{machine}} gpu{{gpu}} {{clock}}")], "hertz", 12, 36),
    ts("GPU clock-event reasons (NVML bitmask)", [("anvesana_gpu_clock_event_reasons" + M, "{{machine}} gpu{{gpu}}")], "none", 0, 44),
    ts("Sampler time per sample", [("anvesana_sampler_duration_seconds" + M, "{{machine}} {{sampler}}")], "s", 12, 44),
    ts("Power by rail (macOS IOReport)", [("anvesana_power_watts" + M, "{{machine}} {{rail}}")], "watt", 0, 52),
]
for i, p in enumerate(panels):
    p["id"] = i + 1
dash = {
    "uid": "anvesana-node-health", "title": "anvesana: node health", "tags": ["anvesana"], "timezone": "browser",
    "schemaVersion": 39, "version": 1, "refresh": "30s", "time": {"from": "now-6h", "to": "now"},
    "templating": {"list": [{"name": "machine", "type": "query", "datasource": DS,
                             "query": {"query": "label_values(anvesana_info, machine)", "refId": "machine"},
                             "definition": "label_values(anvesana_info, machine)", "includeAll": True, "multi": True,
                             "current": {"text": "All", "value": "$__all"}, "refresh": 2}]},
    "panels": panels, "annotations": {"list": []},
}
open(sys.argv[1], "w").write(json.dumps(dash, indent=2) + "\n")
print(len(panels), "panels")
