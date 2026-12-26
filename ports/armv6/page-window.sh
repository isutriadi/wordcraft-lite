#!/usr/bin/env bash
# Page mode without GL: type, format, add a table and an equation, draw a shape, save, reopen, export and recover.
# Usage: page-window.sh [runner...] <wordcraft-lite>
set -euo pipefail
dir=$(mktemp -d)
cd "$dir"
export XDG_STATE_HOME=$dir/state
# In Indonesian, as on most of the devices this is for.
LC_ALL=id_ID.UTF-8 "$@" &
pid=$!
trap 'kill "$pid" 2>/dev/null || true; rm -rf "$dir"' EXIT
find_window() {
  win=$(timeout 90 xdotool search --sync --onlyvisible --name ' - Ruztpi WordCraft$' | head -n1)
  xdotool windowfocus --sync "$win"
}
find_window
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
# Tabel > Sisipkan > Tabel, three columns.
xdotool key alt+e Return Return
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
# A tab stop: a click on the ruler sets it, and the menu of its mark makes it a right tab.
xdotool mousemove --window "$win" 380 84 click 1
sleep 1
xdotool click 1
sleep 0.5
xdotool key a
# An equation: the first structure of the Fractions gallery, then its two parts.
xdotool key alt+equal
xdotool mousemove --window "$win" 160 525 click 1
xdotool key Return
xdotool type 'a+b'
xdotool key Tab
xdotool type '2'
xdotool key Escape
# Draw a rectangle with the Drawing toolbar, then pull its corner to 150 x 100 pixels.
drag() {
  xdotool mousemove --window "$win" "$1" "$2" mousedown 1 mousemove --window "$win" "$3" "$4" mouseup 1
}
# Hold the program meanwhile: on a slow device all of this waits in one batch.
kill -STOP "$pid"
xdotool mousemove --window "$win" 206 525 click 1
drag 500 360 580 400
drag 580 400 650 460
kill -CONT "$pid"
# Pull the top margin down on the ruler at the left.
drag 9 197 9 257
# The task pane: Ctrl+F1 shows it, F6 twice enters it, and the panes follow each other. A new style takes its name from the
# keyboard, and the pane closes again.
xdotool key ctrl+End ctrl+F1 F6 F6 Right Return
xdotool type 'Penutup'
xdotool key Return ctrl+F1
# A comment on the last word opens the comments pane, which Ctrl+F1 closes.
xdotool key ctrl+alt+m
xdotool type 'Periksa'
xdotool key Return ctrl+F1
xdotool key F12
xdotool type 'salinan.docx'
xdotool key Return
wait_for salinan.docx
# Berkas > Ekspor PDF, adding to the front of the suggested name and correcting it.
xdotool key alt+b e Home
xdotool type 'cetak-x'
xdotool key Left Delete Return
wait_for cetak-salinan.pdf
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
m = '{http://schemas.openxmlformats.org/officeDocument/2006/math}'
part = lambda name: ''.join(t.text for t in body.find(f'.//{m}oMath/{m}f/{m}{name}').iter(m + 't'))
assert (part('num'), part('den')) == ('a+b', '2'), (part('num'), part('den'))
stops = [(e.get(w + 'val'), int(e.get(w + 'pos'))) for e in body.iter(w + 'tab') if e.get(w + 'pos')]
assert len(stops) == 1 and stops[0][0] in ('right', 'end') and stops[0][1] > 0, stops
margin = next(body.iter(w + 'pgMar'))
assert int(margin.get(w + 'top')) > int(margin.get(w + 'bottom')), margin.attrib
drawing = '{http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing}'
with ZipFile('salinan.docx') as doc:
    styles = ET.fromstring(doc.read('word/styles.xml'))
made = [s.get(w + 'styleId') for s in styles.findall(w + 'style') if s.find(w + 'name').get(w + 'val') == 'Penutup']
assert len(made) == 1 and made[0] in [e.get(w + 'val') for e in body.iter(w + 'pStyle')], made
with ZipFile('salinan.docx') as doc:
    comments = ET.fromstring(doc.read('word/comments.xml'))
assert [''.join(t.text for t in c.iter(w + 't')) for c in comments.findall(w + 'comment')] == ['Periksa']
assert len(body.findall(f'.//{w}commentRangeStart')) == 1
sizes = [(int(e.get('cx')), int(e.get('cy'))) for e in body.iter(drawing + 'extent')]
assert len(sizes) == 1 and abs(sizes[0][0] / sizes[0][1] - 1.5) < 0.05, sizes
assert open('cetak-salinan.pdf', 'rb').read(5) == b'%PDF-'
print('Page mode: DOCX and PDF hold the typed text, formatting, tab stop, margin, table, equation and shape')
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
# The power fails with unsaved text. The next start brings it back.
records=$dir/state/ruztpi-wordcraft/recovery
xdotool key ctrl+End
xdotool type --delay 8 ' Listrik padam'
for attempt in {1..900}; do
  if compgen -G "$records/*/snapshot-*.json" >/dev/null; then break; fi
  sleep 0.1
done
compgen -G "$records/*/snapshot-*.json"
kill -KILL "$pid"
wait "$pid" || true
LC_ALL=id_ID.UTF-8 "$@" &
pid=$!
find_window
sleep 3
# Berkas > Pulihkan dokumen, unless that dialog already shows. Enter opens the only copy.
xdotool key alt+b d Return
sleep 3
xdotool key F12
xdotool type 'pulih.docx'
xdotool key Return
wait_for pulih.docx
python3 -c "from zipfile import ZipFile; assert 'Listrik padam' in ZipFile('pulih.docx').read('word/document.xml').decode()"
test "$(head -n1 "$dir/state/ruztpi-wordcraft/recent")" = "$PWD/pulih.docx"
xdotool key alt+F4
wait "$pid"
test -z "$(ls "$records")"
echo 'Page mode: typing, tab stop, table, equation, shape, save, reopen, PDF, idle and recovery checks passed without GL'
