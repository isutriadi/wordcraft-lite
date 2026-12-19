#!/bin/sh
set -eu
tmp=$(mktemp -d)
target/debug/wordcraft-lite &
pid=$!
trap 'kill "$pid" 2>/dev/null || true; rm -rf "$tmp"' EXIT
win=$(timeout 45 xdotool search --sync --onlyvisible --name 'WordCraft Lite' | head -n1)
test -n "$win"
xdotool windowfocus --sync "$win"
sleep 2
xdotool type --delay 75 'WordCraft Lite'
xdotool key Return
xdotool type --delay 50 'Raspberry Pi - ARMv6'
xdotool key ctrl+b
sleep 0.5
xdotool key ctrl+l
sleep 1
xdotool type --delay 60 "$tmp/test.txt"
xdotool key ctrl+s
sleep 1
import -window "$win" classic.png
printf 'WordCraft Lite\nRaspberry Pi - ARMv6' > "$tmp/expected"
cmp "$tmp/expected" "$tmp/test.txt"
grep -E 'VmRSS|VmHWM' "/proc/$pid/status"
