#!/usr/bin/env bash
# RUN-20261226-5fd24p for EXP-20261222-fj9379: curiosity's backup restored on rogue, with nothing
# from curiosity but the share and the password. Restores the latest snapshot to a temporary
# directory, has restic verify every restored file's contents, then checks every git repository
# in it. Asks for the backup's password once and never writes it; removes what it restored.
#   notes/runs/RUN-20261226-5fd24p/run.sh        # a first argument replaces the repository
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
out="${YAJNA_RUN_DIR:-$here/out}"; mkdir -p "$out"
repo=${1:-/Volumes/lmb/teraraid/backups/curiosity}
[ -e "$repo/config" ] || neusis smb lmb-teraraid mount
[ -e "$repo/config" ] || { echo "no restic repository at $repo: is the share mounted?" >&2; exit 1; }
t=$(mktemp -d); trap 'chmod -R u+w "$t"; rm -rf "$t"' EXIT
restic=$(nix build --no-link --print-out-paths nixpkgs#restic)/bin/restic
read -rsp "backup password: " RESTIC_PASSWORD; echo
export RESTIC_PASSWORD RESTIC_REPOSITORY="$repo" RESTIC_CACHE_DIR="$t/cache"
{ uname -sm; "$restic" version; } | tee "$out/env.txt"
"$restic" snapshots --latest 1 --compact | tee "$out/snapshot.txt"
rc=0; SECONDS=0
"$restic" restore latest --verify --target "$t/r" > "$out/restore.txt" 2>&1 || rc=$?
echo "restore and verify: exit $rc, ${SECONDS}s" | tee -a "$out/restore.txt"; tail -8 "$out/restore.txt"
unset RESTIC_PASSWORD
ok=0; bad=0; : > "$out/git.txt"
while IFS= read -r g; do
  if git --git-dir="$g" fsck --full --no-dangling > "$t/fsck" 2>&1; then ok=$((ok + 1)); r=ok; else bad=$((bad + 1)); r=BAD; fi
  echo "$r ${g#"$t/r"} $(git --git-dir="$g" log -1 --format='%h %cs' 2>/dev/null || echo 'no commit at HEAD')" | tee -a "$out/git.txt"
  [ $r = ok ] || sed 's/^/    /' "$t/fsck" | head -5 | tee -a "$out/git.txt"
done < <(find "$t/r" -type d \( -name .git -o -name .bare \) -prune)
files=$(find "$t/r" -type f | wc -l | tr -d ' ')
echo "===RESULT=== {\"restic_exit\": $rc, \"files\": $files, \"git_ok\": $ok, \"git_bad\": $bad}" | tee "$out/result.txt"
[ $rc = 0 ] && [ $bad = 0 ] && [ $ok -gt 0 ]
