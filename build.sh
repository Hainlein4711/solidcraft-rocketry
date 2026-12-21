#!/usr/bin/env bash
# Builds the component, checks and tests the package and packs rocketry.zip (without tests).
# Needs: Rust with wasm32-unknown-unknown, wasm-tools, solidcraft-cli (on PATH or in $SOLIDCRAFT_CLI).
set -euo pipefail
cd "$(dirname "$0")"
CLI="${SOLIDCRAFT_CLI:-solidcraft-cli}"
(cd crate && cargo test --quiet && cargo build --release --target wasm32-unknown-unknown)
wasm-tools component new crate/target/wasm32-unknown-unknown/release/rocketry.wasm -o rocketry/rocketry.wasm
"$CLI" plugin check rocketry
"$CLI" plugin test rocketry --require-cases
rm -f rocketry.zip
(cd rocketry && zip -rq ../rocketry.zip plugin.json rocketry.wasm icons choices)
echo "done: rocketry.zip"
