#!/usr/bin/env bash
set -euo pipefail

echo "[1/4] Formatting..."
cargo fmt --all

echo "[2/4] Clippy (deny warnings)..."
cargo clippy --all-targets -- -D warnings

echo "[3/4] Running tests..."
cargo test --all

echo "[4/4] Building release..."
cargo build --release

BIN_PATH="target/release/linebot2-rs"
echo "Built binary at: ${BIN_PATH}"

