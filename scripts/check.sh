#!/usr/bin/env bash
set -euo pipefail

echo "[1/3] Checking rustfmt..."
cargo fmt --all -- --check

echo "[2/3] Running clippy (-D warnings)..."
cargo clippy --workspace --all-targets -- -D warnings

echo "[3/3] Running workspace tests..."
cargo test --workspace

echo "All Kestrel quality gates passed!"
