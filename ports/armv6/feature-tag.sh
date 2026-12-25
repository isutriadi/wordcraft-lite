#!/usr/bin/env bash
# Print the next Lite version, or nothing if HEAD has no unreleased feature or Lite fix.
set -euo pipefail
export LC_ALL=C

# Only numbered Lite tags count. Never assign an existing number on another branch.
pattern='^v0\.([0-9]+)\.[0-9]+$'
tags=$(git tag --list 'v0.*' --sort=-version:refname)
next=1
while read -r tag; do
  if [[ "$tag" =~ $pattern ]]; then
    next=$((10#${BASH_REMATCH[1]} + 1))
    break
  fi
done <<< "$tags"

# Look back across multi-commit pushes and failed builds. A successful retry
# of the same commit or a merge of a published feature must not release twice.
base=
reachable=$(git tag --merged HEAD --list 'v0.*' --sort=-version:refname)
while read -r tag; do
  if [[ "$tag" =~ $pattern ]]; then
    base=$tag
    break
  fi
done <<< "$reachable"
[[ -n "$base" ]] || { echo 'Missing Lite release history' >&2; exit 1; }

paths=(apps/wordcraft-lite crates/doc crates/docx ':(exclude)**/*.md')
range="$base..HEAD"
if git diff --quiet "$range" -- "${paths[@]}"; then
  exit 0
else
  status=$?
  if (( status != 1 )); then exit "$status"; fi
fi

# A conventional feature subject must touch the Lite app or its document model.
# The explicit marker also covers squash/merge titles and split commits.
subjects=$(git log --format=%s "$range" -- "${paths[@]}")
markers=$(git log -1 --format=%H --fixed-strings --grep='[lite-feature]' "$range")
if [[ -n "$markers" ]] || grep -Eq '^feat(\([^)]+\))?!?:[[:space:]]' <<< "$subjects"; then
  printf 'v0.%d.0\n' "$next"
elif grep -Eq '^fix\(lite\)!?:[[:space:]]' <<< "$subjects"; then
  # Fixes alone raise the patch number of the release they correct.
  minor=${base%.*}
  latest=$(git tag --list "$minor.*" --sort=-version:refname | grep -E "$pattern" | sed -n 1p)
  printf '%s.%d\n' "$minor" "$((10#${latest##*.} + 1))"
fi
