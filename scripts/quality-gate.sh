#!/usr/bin/env bash
# Zweck: Einheitliches xbabel-Qualitätsgate (Tests, Clippy, --check).
# Aufruf: ./scripts/quality-gate.sh
# Kontext: AGENTS.md / CI / optionales Pre-Commit; Agenten und Menschen nutzen denselben Pfad.
set -euo pipefail

export PATH="/usr/bin:/bin:/usr/local/bin:/usr/sbin:/sbin:${PATH:-}"

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

echo "[quality-gate] cargo test --workspace --locked"
cargo test --workspace --locked

echo "[quality-gate] cargo clippy --workspace --all-targets --locked -- -D warnings"
cargo clippy --workspace --all-targets --locked -- -D warnings

echo "[quality-gate] cargo run -p xbabel-app --locked -- --check"
cargo run -p xbabel-app --locked -- --check

echo "[quality-gate] OK"
