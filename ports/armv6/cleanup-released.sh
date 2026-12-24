#!/usr/bin/env bash
# Run only after publishing. Snapshot the paginated list before deleting anything.
set -euo pipefail
repo="repos/$GITHUB_REPOSITORY"
[[ "$GITHUB_REPOSITORY" == isutriadi/wordcraft-lite ]]
[[ "$TAG" =~ ^v[0-9]+\.[0-9]+\.[0-9]+$ && "$SOURCE_SHA" =~ ^[0-9a-f]{40}$ ]]
gh api "$repo/git/ref/tags/$TAG" | jq -e --arg sha "$SOURCE_SHA" '.object.sha == $sha'
gh api "$repo/releases/tags/$TAG" > "$RUNNER_TEMP/published.json"
jq -e --arg tag "$TAG" '.tag_name == $tag and .draft == false and (.assets | length == 8)' "$RUNNER_TEMP/published.json"
for file in dist/*; do
  digest=$(sha256sum "$file" | cut -d' ' -f1)
  jq -e --arg name "${file##*/}" --arg hash "sha256:$digest" '
    any(.assets[]; .name == $name and .state == "uploaded" and .digest == $hash and .size > 0)
  ' "$RUNNER_TEMP/published.json"
done

# Check the remote copies as well. If any download or checksum fails, keep the artifacts.
verify=$(mktemp -d)
trap 'rm -rf "$verify"' EXIT
gh release download "$TAG" --repo "$GITHUB_REPOSITORY" --dir "$verify"
cmp dist/SHA256SUMS.txt "$verify/SHA256SUMS.txt"
(cd "$verify" && sha256sum -c SHA256SUMS.txt)

gh api --paginate "$repo/actions/artifacts?per_page=100" | jq -r '
  .artifacts[] | select(.expired == false and
    (.name == "classic-desktop" or .name == "wordcraft-lite-armv6-gnueabihf" or .name == "wordcraft-lite-armv6-musleabihf")) |
    [.id, .workflow_run.id, .workflow_run.head_sha, .size_in_bytes, .name, .digest] | @tsv
' > "$RUNNER_TEMP/lite-artifacts.tsv"
count=0
bytes=0
while IFS=$'\t' read -r id run sha size name digest; do
  [[ "$id" =~ ^[0-9]+$ && "$run" =~ ^[0-9]+$ && "$sha" =~ ^[0-9a-f]{40}$ ]] || continue
  [[ "$size" =~ ^[0-9]+$ ]] || continue
  git merge-base --is-ancestor "$sha" "$SOURCE_SHA" || continue
  if [[ ! -f "$RUNNER_TEMP/run-$run.json" ]]; then
    gh api "$repo/actions/runs/$run" > "$RUNNER_TEMP/run-$run.json"
  fi
  jq -e --arg sha "$sha" --arg repo "$GITHUB_REPOSITORY" --arg build "$BUILD_RUN" '
    .path == ".github/workflows/classic-gui.yml" and .head_sha == $sha and
    .head_repository.full_name == $repo and
    (.status == "completed" or (.id | tostring) == $build)
  ' "$RUNNER_TEMP/run-$run.json" > /dev/null || continue
  if [[ "$run" == "$BUILD_RUN" ]]; then
    jq -e --arg file "$name.zip" --arg hash "$digest" '
      any(.assets[]; .name == $file and .digest == $hash)
    ' "$RUNNER_TEMP/published.json" > /dev/null || continue
  fi
  echo "Removing $name ($id) from Classic GUI run $run at $sha"
  gh api --method DELETE "$repo/actions/artifacts/$id"
  count=$((count + 1))
  bytes=$((bytes + size))
done < "$RUNNER_TEMP/lite-artifacts.tsv"
printf 'Verified %s and removed %d Classic GUI artifacts (%d bytes).\n' "$TAG" "$count" "$bytes" | tee -a "$GITHUB_STEP_SUMMARY"
