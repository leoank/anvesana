#!/usr/bin/env bash
# RUN-20261222-fj94x6 for EXP-20261222-fj9379: a rehearsal of curiosity's backup without the
# lab's share. Takes the paths and excludes from neusis's own configuration, backs them up with
# its restic to a temporary repository, restores that, and compares every file by hash. Also
# checks that the repository holds no readable copy of a known line, and that the Claude login
# is not in it. No sudo, no network share; about a minute.
#   notes/runs/RUN-20261222-fj94x6/run.sh        # NEUSIS=<checkout> for another one
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
out="${YAJNA_RUN_DIR:-$here/out}"; mkdir -p "$out"
neusis=${NEUSIS:-$HOME/workspace/repos/leoank/neusis/main}
t=$(mktemp -d); trap 'rm -rf "$t"' EXIT
nix eval --json "$neusis#nixosConfigurations.curiosity.config.services.restic.backups.lab" \
  --apply 'b: { inherit (b) paths exclude extraBackupArgs; restic = b.package.outPath; }' > "$out/job.json"
restic=$(python3 -I -c 'import json,sys; print(json.load(open(sys.argv[1]))["restic"])' "$out/job.json")/bin/restic
[ -x "$restic" ] || nix build --no-link nixpkgs#restic "$(dirname "$(dirname "$restic")")"
mapfile -t paths < <(python3 -I -c 'import json,sys; print(*json.load(open(sys.argv[1]))["paths"], sep="\n")' "$out/job.json")
mapfile -t extra < <(python3 -I -c 'import json,sys; print(*json.load(open(sys.argv[1]))["extraBackupArgs"], sep="\n")' "$out/job.json")
python3 -I -c 'import json,sys; print(*json.load(open(sys.argv[1]))["exclude"], sep="\n")' "$out/job.json" > "$t/exclude"
export RESTIC_REPOSITORY=$t/repo RESTIC_CACHE_DIR=$t/cache RESTIC_PASSWORD=rehearsal
{ git -C "$neusis" rev-parse HEAD; git -C "$neusis" status --short; "$restic" version; } > "$out/env.txt"
"$restic" init -q
start=$(date +%s)
SECONDS=0; "$restic" backup "${extra[@]}" --exclude-file="$t/exclude" "${paths[@]}" 2>&1 | tail -8 | tee "$out/backup.txt"; echo "backup ${SECONDS}s"
SECONDS=0; "$restic" check --read-data -q; echo "check ${SECONDS}s"
SECONDS=0; "$restic" restore latest --target "$t/restored" -q; echo "restore ${SECONDS}s"
du -sh "$t/repo" | sed "s#$t/##" | tee "$out/size.txt"
# This script's first comment line is in the backup; it must not be readable in the repository.
if grep -rqaF "a rehearsal of curiosity's backup without the" "$t/repo"; then echo "PLAINTEXT in the repository"; exit 1; else echo "no plaintext found in the repository"; fi
[ ! -e "$t/restored$HOME/.claude/.credentials.json" ] && echo "Claude login not in the backup"
python3 -I "$here/compare.py" "$t/restored" "$start" "${paths[@]}" | tee "$out/result.txt"
