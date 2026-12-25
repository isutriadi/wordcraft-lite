#!/usr/bin/env bash
# Exercise the release decision without creating any remote refs.
set -euo pipefail
selector="$PWD/ports/armv6/feature-tag.sh"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
cd "$tmp"
git init -q -b main
git config user.name "Lite workflow test"
git config user.email "lite-test@example.invalid"
app=apps/wordcraft-lite
mkdir -p "$app"
commit_change() {
  echo "$1" >> "$2"
  git add "$2"
  git commit -qm "$1"
}
expect() {
  local actual
  actual=$(bash "$selector")
  if [[ "$actual" != "$1" ]]; then
    printf 'Expected <%s>, got <%s>\n' "$1" "$actual" >&2
    exit 1
  fi
}

commit_change "Initial" "$app/main.rs"
git tag v0.3.0
commit_change "feat: document shortcuts" "$app/README.md"
expect ""
commit_change "fix: typo" "$app/main.rs"
expect ""
commit_change "feat(lite): edit paragraphs" "$app/main.rs"
commit_change "fix: handle empty paragraphs" "$app/main.rs"
expect v0.4.0
git tag v0.4.0
expect ""
commit_change "fix(lite): caret in the name" "$app/main.rs"
expect v0.4.1
git tag v0.4.1
expect ""
commit_change "fix(lite): another" "$app/main.rs"
expect v0.4.2
git tag v0.4.2
git switch -qc other
commit_change "feat: unrelated" other.txt
git tag v0.10.0
git switch -q main
commit_change "Open dialog [lite-feature]" "$app/main.rs"
expect v0.11.0
git revert --no-edit HEAD >/dev/null
expect ""
