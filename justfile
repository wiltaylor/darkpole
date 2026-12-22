set positional-arguments

default:
    @just --list

# Launch the native game. Extra arguments go straight to Darkpole.
run *args:
    cargo run --locked --release --bin darkpole -- "$@"

# Build the browser edition into target/site.
web-build:
    bash tools/web.sh

# Build and serve the game at http://127.0.0.1:8000/
web port="8000": web-build
    python3 -m http.server "$1" --bind 127.0.0.1 --directory target/site

# Check the desktop game and browser build.
test:
    cargo test --release --locked
    cargo check --locked --target wasm32-unknown-unknown --bin darkpole

# Publish the web build to the gh-pages branch of origin.
publish: web-build
    bash tools/pages.sh
