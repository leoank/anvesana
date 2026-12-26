# good for 5 s in a row, within 90 s
good=0
for _ in $(seq 90); do
  if [ -e /sys/module/nvidia_drm ] &&
    grep -qx enabled /sys/class/drm/card*-*/enabled &&
    [ -n "$(loginctl show-seat seat0 -p ActiveSession --value)" ] &&
    pgrep -f 'bin/gnome-shell( |$)' >/dev/null; then
    good=$((good + 1))
    [ "$good" -lt 5 ] || exit 0
  else
    good=0
  fi
  sleep 1
done
echo "no login screen on the NVIDIA driver after 90 s: this boot does not count as good"
exit 1
