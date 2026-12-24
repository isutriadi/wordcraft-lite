#!/usr/bin/env bash
# No GLX, no mouse focus workaround and no long pauses between keystrokes.
set -euo pipefail
dir=$(mktemp -d)
cd "$dir"
"$@" &
pid=$!
trap 'kill "$pid" 2>/dev/null || true; rm -rf "$dir"' EXIT
win=$(timeout 30 xdotool search --sync --onlyvisible --name 'WordCraft Lite - X11' | head -n1)
xdotool windowfocus --sync "$win"
xdotool type --delay 8 'Surat uji ARMv6'
xdotool key Return
xdotool type --delay 8 'Baris kedux'
xdotool key BackSpace
xdotool type a
xdotool key ctrl+s
xdotool type 'draft.txt'
xdotool key Return
for attempt in {1..100}; do
  if [[ -s draft.txt ]]; then break; fi
  sleep 0.1
done
printf 'Surat uji ARMv6\nBaris kedua' | cmp - draft.txt
xdotool key ctrl+n ctrl+o
xdotool type 'draft.txt'
xdotool key Return ctrl+End
xdotool type '!'
xdotool key ctrl+s
xdotool type 'copy.docx'
xdotool key Return
for attempt in {1..100}; do
  if [[ -s copy.docx ]]; then break; fi
  sleep 0.1
done
python3 - <<'PY'
from xml.etree import ElementTree as ET
from zipfile import ZipFile
with ZipFile('copy.docx') as doc:
    root = ET.fromstring(doc.read('word/document.xml'))
    text = ''.join(node.text or '' for node in root.iter('{http://schemas.openxmlformats.org/wordprocessingml/2006/main}t'))
    assert text == 'Surat uji ARMv6Baris kedua!', text
PY
grep -E '^Vm(RSS|HWM):' "/proc/$pid/status"
if grep -E '/(lib(GL|EGL|LLVM|gallium)|.*_dri\.so)' "/proc/$pid/maps"; then exit 1; fi
echo 'Direct X11: burst typing, correction, TXT reopen and DOCX export passed without GL'
