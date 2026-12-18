#!/bin/sh
set -eu
bin=${1:?Pass path of lite_docx}
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
"$bin" check
printf 'Uji & nilai < 10\n\nBagian dua' > "$tmp/input.txt"
"$bin" export "$tmp/input.txt" "$tmp/out.docx"
"$bin" extract "$tmp/out.docx" "$tmp/out.txt"
cmp "$tmp/input.txt" "$tmp/out.txt"
if "$bin" export "$tmp/input.txt" "$tmp/out.txt"; then exit 1; fi
cmp "$tmp/input.txt" "$tmp/out.txt"
if "$bin" extract "$tmp/input.txt" "$tmp/invalid.txt"; then exit 1; fi
test ! -e "$tmp/invalid.txt"
dd if=/dev/zero of="$tmp/large" bs=1024 count=2049 2>/dev/null
if "$bin" export "$tmp/large" "$tmp/large.docx"; then exit 1; fi
test ! -e "$tmp/large.docx"
echo 'PASS: text, existing output, malformed DOCX and input size'
