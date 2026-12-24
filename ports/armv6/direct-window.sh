#!/usr/bin/env bash
# No GLX, no mouse focus workaround and no long pauses between keystrokes.
set -euo pipefail
dir=$(mktemp -d)
cd "$dir"
"$@" &
pid=$!
trap 'kill "$pid" 2>/dev/null || true; rm -rf "$dir"' EXIT
win=$(timeout 30 xdotool search --sync --onlyvisible --name 'Ruztpi WordCraft - X11' | head -n1)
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
# Save a third copy via File > Save As. Check each new command returns input
# to the editor and that a click on the disk icon invokes the same action.
xdotool key F10 Right Left Down Down Return
xdotool type 'menu.txt'
xdotool key Return
xdotool key ctrl+r ctrl+r ctrl+minus ctrl+equal ctrl+g
xdotool key F6 Right Escape
xdotool type --delay 8 ' X11'
xdotool mousemove --window "$win" 78 38 click 1
xdotool type 'icons.txt'
xdotool key Return
for attempt in {1..100}; do
  if [[ -s icons.txt ]]; then break; fi
  sleep 0.1
done
printf 'Surat uji ARMv6\nBaris kedua!' | cmp - menu.txt
printf 'Surat uji ARMv6\nBaris kedua! X11' | cmp - icons.txt
echo "Direct X11: menu and toolbar saved correct copies"
# Format separate runs. Exercise both keyboard actions and both native icons.
# The second save uses the styles imported by reopening the first DOCX.
xdotool key ctrl+n
xdotool type 'Ini adalah Ruztpi WordCraft'
xdotool key Home shift+Right shift+Right shift+Right ctrl+b ctrl+b
xdotool mousemove --window "$win" 266 38 click 1
xdotool key ctrl+z ctrl+y
xdotool key End shift+Left shift+Left shift+Left shift+Left
xdotool mousemove --window "$win" 295 38 click 1
xdotool key ctrl+u ctrl+z
xdotool key End ctrl+s
xdotool type 'format.docx'
xdotool key Return
for attempt in {1..100}; do
  if [[ -s format.docx ]]; then break; fi
  sleep 0.1
done
xdotool key ctrl+n ctrl+o
xdotool type 'format.docx'
xdotool key Return ctrl+End ctrl+s
xdotool type 'reopen.docx'
xdotool key Return
for attempt in {1..100}; do
  if [[ -s reopen.docx ]]; then break; fi
  sleep 0.1
done
python3 - <<'PY'
from xml.etree import ElementTree as ET
from zipfile import ZipFile
w = '{http://schemas.openxmlformats.org/wordprocessingml/2006/main}'
for path in ['format.docx', 'reopen.docx']:
    with ZipFile(path) as doc:
        root = ET.fromstring(doc.read('word/document.xml'))
    spans = {'b': '', 'u': ''}
    text = ''
    for run in root.iter(w+'r'):
        part = ''.join(node.text or '' for node in run.iter(w+'t'))
        text += part
        for key in spans:
            prop = run.find(w+'rPr/'+w+key)
            if prop is not None and prop.get(w+'val', 'true') not in ('none', 'false', 'off', '0'):
                spans[key] += part
    assert text == 'Ini adalah Ruztpi WordCraft', (path, text)
    assert spans == {'b': 'Ini', 'u': 'Lite'}, (path, spans)
print('Direct X11: bold and underline survived DOCX reopen')
PY
if [[ -n ${X11_PREVIEW:-} ]]; then
  xdotool key ctrl+g
  sleep 0.3
  import -window "$win" "$X11_PREVIEW"
  # Check the toolbar crop independently of text, selection and document colors.
  colors=$(convert "$X11_PREVIEW" -crop 280x16+10+30 -format '%k' info:)
  test "$colors" -ge 8
fi
grep -E '^Vm(RSS|HWM):' "/proc/$pid/status"
if grep -E '/(lib(GL|EGL|LLVM|gallium)|.*_dri\.so)' "/proc/$pid/maps"; then exit 1; fi
echo 'Direct X11: burst typing, correction, TXT reopen and DOCX export passed without GL'
