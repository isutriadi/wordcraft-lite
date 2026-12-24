#!/usr/bin/env bash
set -euo pipefail
# Alpine 3.23 ships llvmpipe as its software driver. Keep one worker on ARM1176.
export LIBGL_ALWAYS_SOFTWARE=1 GALLIUM_DRIVER=llvmpipe LP_NUM_THREADS=1 LIBGL_DEBUG=verbose
dir=$(mktemp -d)
cd "$dir"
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
echo "X11 window $win is visible"
sleep 10
xdotool type --delay 150 'Alpine ARMv6'
sleep 5
xdotool key ctrl+l
sleep 4
xdotool key ctrl+a
xdotool type --delay 250 'check.txt'
sleep 4
xdotool key ctrl+s
for attempt in {1..40}; do
  kill -0 "$pid" || { wait "$pid"; exit 1; }
  if [[ -s "$dir/check.txt" ]]; then break; fi
  sleep 1
done
ls -l
printf 'Alpine ARMv6' | cmp - "$dir/check.txt"
echo "ARM1176 musl X11 edit and save passed"
