# try-system <system>   add a built system to the boot menu and start it at the next boot only
# try-system drop       take it out of the menu
# The default stays what it is, so any later boot, a forced power-off included, is back on it.
set -euo pipefail
profile=/nix/var/nix/profiles/system-profiles/trial
entries=/boot/loader/entries

[ "$(id -u)" = 0 ] || { echo "run it with sudo" >&2; exit 1; }
[ $# = 1 ] || { echo "usage: try-system <built system> | drop" >&2; exit 1; }

# the system the menu starts by default, which rewrites the menu and so stays the default
default=$(awk '$1 == "preferred" || $1 == "default" { print $2; exit }' /efi/loader/loader.conf)
entry=$(find "$entries" -name "${default%.conf}*.conf" | head -n 1)
[ -n "$entry" ] || { echo "no menu entry for the default, $default" >&2; exit 1; }
system=$(sed -n 's|^options.* init=\(/nix/store/[^ ]*\)/init.*|\1|p' "$entry")
[ -n "$system" ] || system=$(sed -n 's|^options init=\(/nix/store/[^ ]*\)/init.*|\1|p' "$entry")
[ -x "$system/bin/switch-to-configuration" ] || { echo "cannot tell the default system from $entry" >&2; exit 1; }

if [ "$1" = drop ]; then
  rm -f "$profile" "$profile"-*-link
  "$system/bin/switch-to-configuration" boot
  echo "dropped; the default is still $system"
  exit 0
fi

trial=$(readlink -f "$1")
[ -x "$trial/bin/switch-to-configuration" ] || { echo "$1 is not a built system" >&2; exit 1; }
[ "$trial" != "$system" ] || { echo "that is the default system already" >&2; exit 1; }
mkdir -p "${profile%/*}"
nix-env -p "$profile" --set "$trial"
"$system/bin/switch-to-configuration" boot
entry=$(grep -l " init=$trial/init\|^options init=$trial/init" "$entries"/nixos-*.conf | head -n 1)
[ -n "$entry" ] || { echo "the trial has no menu entry" >&2; exit 1; }
id=$(basename "$entry" | sed -E 's/(\+[0-9]+(-[0-9]+)?)?\.conf$/.conf/')
bootctl set-oneshot "$id"
echo "the next boot starts $trial, once; after that it is $system again"
