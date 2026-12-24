#!/usr/bin/env bash
set -euo pipefail
# Alpine 3.23 ships llvmpipe as its software driver. Keep one worker on ARM1176.
export LIBGL_ALWAYS_SOFTWARE=1 GALLIUM_DRIVER=llvmpipe LP_NUM_THREADS=1 LIBGL_DEBUG=verbose
dir=$(mktemp -d)
cd "$dir"
qemu-arm-static -cpu arm1176 -L "$ALPINE_ROOT" "$1" --classic &
pid=$!
trap 'kill "$pid" 2>/dev/null || true' EXIT
for attempt in {1..90}; do
  kill -0 "$pid" || { wait "$pid"; exit 1; }
  win=$(xdotool search --onlyvisible --name 'Ruztpi WordCraft' | head -n1 || true)
  if [[ -n "$win" ]]; then break; fi
  sleep 1
done
test -n "$win"
xdotool windowfocus --sync "$win"
echo "X11 window $win is visible"
# Xvfb has no window manager. Give Mesa time to present the first frame,
# then explicitly focus the multi-line editor on the paper.
xdotool getwindowgeometry "$win"
sleep 15
xdotool mousemove --window "$win" 200 245
sleep 2
xdotool click 1
sleep 5
xdotool type --delay 300 'Alpine ARMv6'
sleep 8
xdotool key --delay 200 ctrl+l
sleep 6
xdotool type --delay 250 'check.txt'
sleep 5
xdotool key ctrl+s
for attempt in {1..40}; do
  kill -0 "$pid" || { wait "$pid"; exit 1; }
  if [[ -s "$dir/check.txt" ]]; then break; fi
  sleep 1
done
ls -l
if [[ -f check.txt ]]; then od -c check.txt; fi
printf 'Alpine ARMv6' | cmp - "$dir/check.txt"
echo "ARM1176 musl X11 edit and save passed"
