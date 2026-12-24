#!/bin/sh
set -eu
tmp=$(mktemp -d)
bash ports/armv6/page-window.sh "$PWD/target/debug/wordcraft-lite" --page
target/debug/wordcraft-lite --classic &
pid=$!
trap 'kill "$pid" 2>/dev/null || true; rm -rf "$tmp"' EXIT
win=$(timeout 45 xdotool search --sync --onlyvisible --name 'Ruztpi WordCraft' | head -n1)
test -n "$win"
xdotool windowfocus --sync "$win"
sleep 2
xdotool type --delay 75 'Ruztpi WordCraft'
xdotool key Return
xdotool type --delay 50 'Raspberry Pi - ARMv6'
# Apply styles after typing: select the heading, then a word in the second paragraph.
xdotool key --delay 180 ctrl+Home shift+End ctrl+b ctrl+e
xdotool key --delay 180 ctrl+End ctrl+shift+Left ctrl+i ctrl+z ctrl+y Right
sleep 0.5
# Save As appends .docx, and a second attempt cannot overwrite the first file.
xdotool key ctrl+s
sleep 1
xdotool type --delay 55 "$tmp/test"
xdotool key Return
sleep 1
test -s "$tmp/test.docx"
before=$(stat -c '%i:%y' "$tmp/test.docx")
xdotool key ctrl+s
sleep 1
xdotool type --delay 55 'test.docx'
xdotool key Return
sleep 0.5
xdotool key Escape
sleep 0.5
test "$before" = "$(stat -c '%i:%y' "$tmp/test.docx")"
check_docx() {
echo "Checking $1"
python3 - "$1" "${2:-ARMv6}" <<'PY'
from xml.etree import ElementTree as ET
from zipfile import ZipFile
import sys
w = "{http://schemas.openxmlformats.org/wordprocessingml/2006/main}"
with ZipFile(sys.argv[1]) as f:
    ps = ET.fromstring(f.read('word/document.xml')).findall(f"{w}body/{w}p")
def runs(p, prop):
    for r in p.findall(w+"r"):
        tag = r.find(f"{w}rPr/{w}{prop}")
        if tag is not None and tag.get(w+"val", "true") not in ("false","off","0"):
            yield "".join(t.text or "" for t in r.iter(w+"t"))
assert len(ps) == 2
assert ps[0].find(f"{w}pPr/{w}jc").get(w+"val") == "center"
assert "".join(runs(ps[0], "b")) == "Ruztpi WordCraft"
assert not "".join(runs(ps[1], "b"))
italic = "".join(runs(ps[1], "i")).strip()
assert italic == sys.argv[2], (sys.argv[1], italic, sys.argv[2], "".join(t.text or "" for t in ps[1].iter(w+"t")))
PY
}
check_docx "$tmp/test.docx"
xdotool key ctrl+n
sleep 0.5
# Open remembers the folder. Pick the only document by keyboard.
xdotool key ctrl+o
sleep 1
xdotool key --delay 300 Down Return
sleep 1
# Re-export from the GUI import path and check both paragraphs again.
xdotool key ctrl+l
sleep 0.5
xdotool type --delay 40 "$tmp/reopened.docx"
xdotool key ctrl+s
sleep 1
check_docx "$tmp/reopened.docx"
xdotool key ctrl+s
sleep 1
xdotool type --delay 70 'test.txt'
xdotool key Return
sleep 1
printf 'Ruztpi WordCraft\nRaspberry Pi - ARMv6' > "$tmp/expected"
cmp "$tmp/expected" "$tmp/test.txt"
# Verify Escape discards a tentative name, not the document.
xdotool key ctrl+s
sleep 1
xdotool type --delay 70 'cancelled'
xdotool key Escape
sleep 0.6
test ! -e "$tmp/cancelled.docx"
mkdir "$tmp/Letters" "$tmp/Reports"
xdotool key ctrl+o
sleep 1
xdotool key --delay 180 Down Down Down
sleep 0.6
xdotool key Escape
sleep 0.6
# Use the actual search controls and verify replacement text and formatting in DOCX.
save_as_path() {
    xdotool key ctrl+l
    sleep 0.6
    xdotool type --delay 45 "$1"
    xdotool key ctrl+s
    sleep 1
}
xdotool key ctrl+h
sleep 0.6
xdotool type --delay 80 'armv6'
xdotool key alt+w
sleep 0.5
xdotool type --delay 80 'ARM1176'
xdotool key alt+a
sleep 0.6
save_as_path "$tmp/changed.docx"
check_docx "$tmp/changed.docx" ARM1176
xdotool key --delay 300 ctrl+z ctrl+f ctrl+a
xdotool type --delay 80 'armv6'
xdotool key --delay 300 Return F3 ctrl+h alt+r
sleep 0.6
save_as_path "$tmp/single.docx"
check_docx "$tmp/single.docx" ARM1176
xdotool key ctrl+z
sleep 0.6
save_as_path "$tmp/restored.docx"
check_docx "$tmp/restored.docx"
# Format the active paragraph. Cancel a second edit, then check actual DOCX attributes.
xdotool key --delay 260 F3 Escape ctrl+End ctrl+shift+p
sleep 0.8
xdotool key --delay 260 ctrl+t ctrl+5 ctrl+Return
sleep 0.6
xdotool key ctrl+shift+p
sleep 0.6
xdotool key --delay 260 ctrl+2 Escape
sleep 0.6
save_as_path "$tmp/paragraph.docx"
check_docx "$tmp/paragraph.docx"
check_settings() {
python3 - "$1" <<'PY'
from xml.etree import ElementTree as ET
from zipfile import ZipFile
import sys
w = "{http://schemas.openxmlformats.org/wordprocessingml/2006/main}"
with ZipFile(sys.argv[1]) as f:
    ps = ET.fromstring(f.read("word/document.xml")).findall(f"{w}body/{w}p")
ind = ps[1].find(f"{w}pPr/{w}ind")
spacing = ps[1].find(f"{w}pPr/{w}spacing")
assert ind is not None and ind.get(w+"hanging") == "360", ET.tostring(ps[1])
assert ind.get(w+"left", ind.get(w+"start")) == "360", ind.attrib
assert spacing is not None and spacing.get(w+"line") == "360", ET.tostring(ps[1])
assert spacing.get(w+"lineRule", "auto") == "auto"
other = ps[0].find(f"{w}pPr/{w}spacing")
assert other is None or other.get(w+"line") != "360"
PY
}
check_settings "$tmp/paragraph.docx"
xdotool key --delay 300 ctrl+n ctrl+l
sleep 0.5
xdotool type --delay 50 "$tmp/paragraph.docx"
xdotool key ctrl+o
sleep 0.6
save_as_path "$tmp/paragraph-reopened.docx"
check_docx "$tmp/paragraph-reopened.docx"
check_settings "$tmp/paragraph-reopened.docx"
xdotool key --delay 280 ctrl+End ctrl+shift+p
sleep 0.8
import -window "$win" classic.png
grep -E 'VmRSS|VmHWM' "/proc/$pid/status"
