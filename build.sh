#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
CLI="${SOLIDCRAFT_CLI:-solidcraft-cli}"
(cd crate && cargo test --quiet && cargo build --release --target wasm32-unknown-unknown)
wasm-tools component new crate/target/wasm32-unknown-unknown/release/fpv_parts.wasm -o fpv-parts/fpv-parts.wasm
"$CLI" plugin check fpv-parts
"$CLI" plugin test fpv-parts --require-cases
SOLIDCRAFT_CLI="$CLI" node scripts/check-reuse.mjs fpv-parts
rm -f fpv-parts.zip
(cd fpv-parts && zip -rq ../fpv-parts.zip plugin.json fpv-parts.wasm icons)
echo "done: fpv-parts.zip"
