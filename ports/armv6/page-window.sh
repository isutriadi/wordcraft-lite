#!/usr/bin/env bash
# Page mode without GL: type, format, add a table, save, reopen and export.
# Usage: page-window.sh [runner...] <wordcraft-lite>
set -euo pipefail
dir=$(mktemp -d)
cd "$dir"
# In Indonesian, as on most of the devices this is for.
LC_ALL=id_ID.UTF-8 "$@" &
pid=$!
trap 'kill "$pid" 2>/dev/null || true; rm -rf "$dir"' EXIT
win=$(timeout 90 xdotool search --sync --onlyvisible --name ' - Ruztpi WordCraft$' | head -n1)
xdotool windowfocus --sync "$win"
wait_for() {
  for attempt in {1..600}; do
    if [[ -s $1 ]]; then return; fi
    sleep 0.1
  done
  echo "$1 was not written" >&2
  exit 1
}
xdotool key ctrl+e ctrl+b
xdotool type --delay 8 'LAPORAN'
xdotool key ctrl+b Return ctrl+j
xdotool type --delay 8 'Baris kedux'
xdotool key BackSpace
xdotool type 'a'
xdotool key Return
# Tabel > Sisipkan tabel, three columns.
xdotool key alt+e Return
xdotool type '3'
xdotool key Return
xdotool type 'Nama'
xdotool key Tab
xdotool type 'Jumlah'
xdotool key ctrl+s
xdotool type 'laporan'
xdotool key Return
wait_for laporan.docx
# Close it, open it again from the list and save a copy, so the file is read as well as written.
xdotool key ctrl+w ctrl+o End Return
xdotool key ctrl+End
xdotool type 'Akhir'
xdotool key F12
xdotool type 'salinan.docx'
xdotool key Return
wait_for salinan.docx
# Berkas > Ekspor PDF.
xdotool key alt+b e Return
wait_for salinan.pdf
python3 - <<'PY'
from xml.etree import ElementTree as ET
from zipfile import ZipFile
w = '{http://schemas.openxmlformats.org/wordprocessingml/2006/main}'
for path, last in [('laporan.docx', ''), ('salinan.docx', 'Akhir')]:
    with ZipFile(path) as doc:
        body = ET.fromstring(doc.read('word/document.xml')).find(w + 'body')
    text = lambda e: ''.join(t.text or '' for t in e.iter(w + 't'))
    paragraphs = body.findall(w + 'p')
    assert [text(p) for p in paragraphs] == ['LAPORAN', 'Baris kedua', last], (path, [text(p) for p in paragraphs])
    assert paragraphs[0].find(f'{w}pPr/{w}jc').get(w + 'val') == 'center', path
    assert paragraphs[0].find(f'{w}r/{w}rPr/{w}b') is not None, path
    rows = body.findall(f'{w}tbl/{w}tr')
    assert [[text(c) for c in r.findall(w + 'tc')] for r in rows] == [['Nama', 'Jumlah', ''], ['', '', '']], path
assert open('salinan.pdf', 'rb').read(5) == b'%PDF-'
print('Page mode: DOCX and PDF hold the typed text, formatting and table')
PY
if [[ -n ${PAGE_PREVIEW:-} ]]; then import -window "$win" "$PAGE_PREVIEW"; fi
grep -E '^(Vm(RSS|HWM)|RssAnon):' "/proc/$pid/status"
if grep -E '/(lib(GL|EGL|LLVM|gallium)|.*_dri\.so)' "/proc/$pid/maps"; then exit 1; fi
# Nothing may run between events: no timer, no blinking, no polling.
ticks() { awk '{ print $14 + $15 }' "/proc/$pid/stat"; }
sleep 1
before=$(ticks)
sleep 2
idle=$(($(ticks) - before))
test "$idle" -le 2 || { echo "Busy while idle: $idle ticks" >&2; exit 1; }
xdotool key alt+F4
wait "$pid"
echo 'Page mode: typing, table, save, reopen, PDF and idle checks passed without GL'
