#!/usr/bin/env bash
# Run after tools/web.sh. Publish only the generated site. Use a private
# Git index so local files, staging and the checked-out branch stay put.
set -euo pipefail
cd "$(dirname -- "$0")/.."
test -s target/site/index.html
test -s target/site/darkpole_bg.wasm
gitdir="$(git rev-parse --absolute-git-dir)"
scratch="$(mktemp -d "$PWD/target/pages.XXXXXXXX")"
trap 'rm -rf "$scratch"' EXIT
version="$(git describe --always --dirty)"
export GIT_INDEX_FILE="$scratch/index"
(
    cd target/site
    git --git-dir="$gitdir" --work-tree="$PWD" add --force --all -- .
)
tree="$(git write-tree)"
parents=()
remote="$(git ls-remote --heads origin refs/heads/gh-pages)"
if [[ -n "$remote" ]]; then
    git fetch --quiet --no-tags origin refs/heads/gh-pages
    parent="$(git rev-parse FETCH_HEAD)"
    if [[ "$tree" == "$(git rev-parse "$parent^{tree}")" ]]; then
        echo "The same build is already on gh-pages."
        exit 0
    fi
    parents=(-p "$parent")
fi
commit="$(git commit-tree "$tree" "${parents[@]}" -m "Publish Darkpole browser build $version")"
git push origin "$commit:refs/heads/gh-pages"
