#!/usr/bin/env bash
# Curiosity's speakers on Linux, measured with a Blue Yeti USB microphone at the listening
# position (EXP-20261121-h11gbm): the plain speaker sink and Speakers (DSP), each with three
# exponential sweeps (scripts/speaker-sweep.py). Run from the repo root as the desktop user with
# the Yeti plugged in (cardioid, gain fixed and noted) and the room quiet. Volumes are set here;
# the previous ones are put back at the end.
set -eu
out=${YAJNA_RUN_DIR:-$(dirname "$0")}
SPK=alsa_output.platform-mtk_sdw_mc.HiFi__Speaker__sink
DSP=audio_effect.n1x-speakers
MIC=$(pw-dump | python3 -c 'import json,sys; print(next(o["info"]["props"]["node.name"] for o in json.load(sys.stdin) if o.get("type")=="PipeWire:Interface:Node" and o["info"]["props"].get("media.class")=="Audio/Source" and "yeti" in (o["info"]["props"].get("node.description","")+o["info"]["props"].get("node.name","")).lower()))')
id() { pw-dump | python3 -c "import json,sys; print(next(o['id'] for o in json.load(sys.stdin) if o.get('type')=='PipeWire:Interface:Node' and o['info']['props'].get('node.name')=='$1'))"; }
vol() { wpctl get-volume "$(id "$1")" | awk '{print $2}'; }
spk0=$(vol $SPK); dsp0=$(vol $DSP); mic0=$(vol "$MIC")
trap 'wpctl set-volume "$(id $SPK)" $spk0; wpctl set-volume "$(id $DSP)" $dsp0; wpctl set-volume "$(id "$MIC")" $mic0' EXIT
echo "mic: $MIC; volumes before: speakers $spk0, DSP $dsp0, mic $mic0"
wpctl set-volume "$(id "$MIC")" 1.0
run() { nix develop -c anvesana-fhs -c "uv run python scripts/speaker-sweep.py measure $1 --sink $2 --source $MIC"; }
# 1. The plain sink at 50 %.
wpctl set-volume "$(id $SPK)" 0.5
run "$out/linux-plain" $SPK
# 2. Speakers (DSP): it holds the hardware sink at 100 % and carries the volume itself (its
#    loudness compensation depends on that volume), at 50 %.
wpctl set-volume "$(id $SPK)" 1.0; wpctl set-volume "$(id $DSP)" 0.5
run "$out/linux-dsp" $DSP
