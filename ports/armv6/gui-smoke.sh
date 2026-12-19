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
# Apply styles after typing: select the heading, then a word in the second paragraph.
xdotool key --delay 180 ctrl+Home shift+End ctrl+b ctrl+e
xdotool key --delay 180 ctrl+End ctrl+shift+Left ctrl+i ctrl+z ctrl+y Right
sleep 0.5
xdotool key ctrl+l
sleep 1
xdotool type --delay 60 "$tmp/test.docx"
xdotool key ctrl+s
sleep 1
check_docx() {
python3 - "$1" <<'PY'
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
assert "".join(runs(ps[0], "b")) == "WordCraft Lite"
assert not "".join(runs(ps[1], "b"))
assert "".join(runs(ps[1], "i")).strip() == "ARMv6"
PY
}
check_docx "$tmp/test.docx"
xdotool key ctrl+n
sleep 0.5
xdotool key ctrl+l
sleep 0.5
xdotool type --delay 60 "$tmp/test.docx"
xdotool key ctrl+o
sleep 0.5
# Re-export from the GUI import path and check both paragraphs again.
xdotool key ctrl+l
sleep 0.5
xdotool type --delay 40 "$tmp/reopened.docx"
xdotool key ctrl+s
sleep 1
check_docx "$tmp/reopened.docx"
xdotool key ctrl+l
sleep 1
xdotool type --delay 60 "$tmp/test.txt"
xdotool key ctrl+s
sleep 1
import -window "$win" classic.png
printf 'WordCraft Lite\nRaspberry Pi - ARMv6' > "$tmp/expected"
cmp "$tmp/expected" "$tmp/test.txt"
grep -E 'VmRSS|VmHWM' "/proc/$pid/status"
