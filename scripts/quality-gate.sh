#!/usr/bin/env bash
# Zweck: Einheitliches xbabel-Qualitätsgate (rustfmt, Tests, Clippy, --check).
# Aufruf: ./scripts/quality-gate.sh
# Kontext: AGENTS.md / CI / optionales Pre-Commit; Agenten und Menschen nutzen denselben Pfad.
set -euo pipefail

export PATH="/usr/bin:/bin:/usr/local/bin:/usr/sbin:/sbin:${PATH:-}"

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

# shellcheck source=scripts/lib/cargo-lock.sh
source "$ROOT/scripts/lib/cargo-lock.sh"
xbabel_cargo_lock quality-gate

# Formatierung nur für eigenen Code. Upstream-Crates unter vendor/teams-engine/vendor/
# (z. B. deep_filter) werden als Path-Dependency automatisch Workspace-Member;
# `cargo fmt --all` würde sie umformatieren. Darum -p pro eigenem Paket.
FMT_ARGS=()
for manifest in crates/*/Cargo.toml vendor/teams-engine/crates/*/Cargo.toml tools/*/seeder/Cargo.toml; do
  FMT_ARGS+=(-p "$(sed -n 's/^name *= *"\(.*\)"$/\1/p' "$manifest" | head -n 1)")
done
echo "[quality-gate] cargo fmt --check (eigene Pakete, ohne vendor/teams-engine/vendor)"
cargo fmt --check "${FMT_ARGS[@]}"

echo "[quality-gate] cargo test --workspace --locked"
cargo test --workspace --locked

echo "[quality-gate] cargo clippy --workspace --all-targets --locked -- -D warnings"
cargo clippy --workspace --all-targets --locked -- -D warnings

# Die Dev-Fixtures (Feature `screenshot-fixtures`) sind nicht im Workspace-Lauf; ihre
# Tests und Lints laufen hier einmal mit dem Feature, nur für die App-Crate.
echo "[quality-gate] cargo test -p xbabel-app --features screenshot-fixtures (dev fixtures)"
cargo test -p xbabel-app --locked --bins --features screenshot-fixtures -- screenshot_fixture screen_state

echo "[quality-gate] cargo clippy -p xbabel-app --features screenshot-fixtures -- -D warnings"
cargo clippy -p xbabel-app --all-targets --locked --features screenshot-fixtures -- -D warnings

echo "[quality-gate] cargo run -p xbabel-app --locked -- --check"
cargo run -p xbabel-app --locked -- --check

echo "[quality-gate] OK"
