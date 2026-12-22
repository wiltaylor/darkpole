#!/usr/bin/env bash
# Build a portable static site. Every request made by the game is relative
# to the deployed index, including on a GitHub Pages project subpath.
set -euo pipefail
cd "$(dirname -- "$0")/.."
export CARGO_TARGET_DIR="$PWD/target"
triple=wasm32-unknown-unknown
if command -v rustup >/dev/null && ! rustup target list --installed | grep -qx "$triple"; then
    rustup target add "$triple"
fi
# Keep local build paths out of the public binary's panic locations.
if [[ -z ${CARGO_ENCODED_RUSTFLAGS+x} && -z ${RUSTFLAGS+x} ]]; then
    export CARGO_ENCODED_RUSTFLAGS="--remap-path-prefix=$HOME=/build"$'\x1f'"--remap-path-prefix=$PWD=/darkpole"
fi
cargo build --locked --release --bin darkpole --target "$triple"

# The generator and crate use a versioned binary interface. Keep project
# tools under target instead of changing the user's global Cargo tools.
version="$(awk '/^name = "wasm-bindgen"$/ { getline; gsub(/"/, "", $3); print $3; exit }' Cargo.lock)"
test -n "$version"
tool=""
for candidate in wasm-bindgen target/web-tools/bin/wasm-bindgen; do
    if [[ "$("$candidate" --version 2>/dev/null || :)" == "wasm-bindgen $version" ]]; then
        tool="$candidate"
        break
    fi
done
if [[ -z "$tool" ]]; then
    cargo install wasm-bindgen-cli --locked --version "=$version" --root target/web-tools
    tool=target/web-tools/bin/wasm-bindgen
fi

stage="$(mktemp -d "$PWD/target/web.XXXXXXXX")"
trap 'rm -rf "$stage"' EXIT
# The prebuilt and Cargo-installed CLIs have different producer metadata.
# Omit it so a tool installation method alone cannot trigger a redeploy.
"$tool" --target web --no-typescript --remove-name-section --remove-producers-section \
    --out-name darkpole --out-dir "$stage" \
    "target/$triple/release/darkpole.wasm"
cp web/{index.html,play.js,touch.js,style.css,hearth.webp,crest.png} "$stage/"
cp assets/fonts/{Cinzel,FiraSansCondensed-Medium}.ttf "$stage/"
mkdir "$stage/notices"
cp assets/fonts/*-OFL.txt "$stage/notices/"
python3 tools/notices.py "$triple" "$stage/notices/rust-packages.txt"
rust_docs="$(rustc --print sysroot)/share/doc/rust"
if [[ -f "$rust_docs/COPYRIGHT-library.html" ]]; then
    cp "$rust_docs/COPYRIGHT-library.html" "$stage/notices/rust-standard-library.html"
fi
# A single cache key keeps the JS bindings and the matching WASM together.
python3 - "$stage" <<'PY'
from hashlib import sha256
from pathlib import Path
import sys
root = Path(sys.argv[1])
digest = sha256()
for asset in sorted(root.iterdir()):
    if asset.is_file():
        digest.update(asset.read_bytes())
index = root / "index.html"
wasm_size = (root / "darkpole_bg.wasm").stat().st_size
index.write_text(index.read_text().replace("__BUILD__", digest.hexdigest()[:12]).replace("__BYTES__", str(wasm_size)))
PY
touch "$stage/.nojekyll"
rm -rf target/site
mv "$stage" target/site
echo "Darkpole is ready in target/site"
