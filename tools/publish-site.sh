#!/usr/bin/env bash
# Builds the website and puts it online, as a new commit on the gh-pages branch. Your own branch isn't touched.
set -euo pipefail
cd "$(dirname "$0")/.."
node tools/site.mjs
git fetch -q origin
export GIT_INDEX_FILE; GIT_INDEX_FILE="$(git rev-parse --absolute-git-dir)/site-index"
rm -f "$GIT_INDEX_FILE"
git --work-tree=dist/site add -A -f .
tree=$(git write-tree)
rm -f "$GIT_INDEX_FILE"
parent=()
if git rev-parse -q --verify origin/gh-pages >/dev/null; then
  parent=(-p origin/gh-pages)
  if [[ "$(git rev-parse 'origin/gh-pages^{tree}')" == "$tree" ]]; then
    echo "The website is already up to date."
    exit 0
  fi
fi
commit=$(git commit-tree "$tree" "${parent[@]}" -m "Update the website")
git push origin "$commit:refs/heads/gh-pages"
