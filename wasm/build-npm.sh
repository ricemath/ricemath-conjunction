#!/usr/bin/env bash
# Build the WebAssembly module and put it, with the licence files, into the npm package folder
# wasm/js/. The copied files are git-ignored; a built .wasm is never committed.
# Run from anywhere: wasm/build-npm.sh [extra cargo arguments, for example --offline]
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
cargo build --locked --release --target wasm32-unknown-unknown --manifest-path wasm/Cargo.toml "$@"
target_dir="${CARGO_TARGET_DIR:-$root/target}"
cp "$target_dir/wasm32-unknown-unknown/release/ricemath_conjunction_wasm.wasm" wasm/js/conjunction.wasm
for f in LICENSE-MIT LICENSE-APACHE NOTICE; do
  cp "$f" "wasm/js/$f"
done
echo "build-npm: wasm/js/conjunction.wasm and the licence files are ready"
