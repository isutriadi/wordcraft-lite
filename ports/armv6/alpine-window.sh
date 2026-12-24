#!/usr/bin/env bash
set -euo pipefail
export LIBGL_ALWAYS_SOFTWARE=1 GALLIUM_DRIVER=softpipe
qemu-arm-static -cpu arm1176 -L "$ALPINE_ROOT" "$1" &
pid=$!
trap 'kill "$pid" 2>/dev/null || true' EXIT
for attempt in {1..90}; do
  kill -0 "$pid" || { wait "$pid"; exit 1; }
  win=$(xdotool search --onlyvisible --name 'WordCraft Lite' | head -n1 || true)
  if [[ -n "$win" ]]; then break; fi
  sleep 1
done
test -n "$win"
xdotool windowfocus --sync "$win"
sleep 6
xdotool type --delay 150 'Alpine ARMv6'
sleep 4
xdotool key ctrl+l
sleep 3
dir=$(mktemp -d)
xdotool type --delay 180 "$dir/check.txt"
sleep 2
xdotool key ctrl+s
for attempt in {1..40}; do
  if [[ -s "$dir/check.txt" ]]; then break; fi
  sleep 1
done
printf 'Alpine ARMv6' | cmp - "$dir/check.txt"
echo "ARM1176 musl X11 edit and save passed"
