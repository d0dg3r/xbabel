#!/usr/bin/env bash
# Zweck: Einheitliches xbabel-Qualitätsgate (rustfmt, Tests, Clippy, --check).
# Aufruf: ./scripts/quality-gate.sh          volles Gate
#         ./scripts/quality-gate.sh --fast   nur rustfmt + Clippy, ohne Tests (CI bei PR und Merge)
# Kontext: AGENTS.md / CI / optionales Pre-Commit; Agenten und Menschen nutzen denselben Pfad.
set -euo pipefail

export PATH="/usr/bin:/bin:/usr/local/bin:/usr/sbin:/sbin:${PATH:-}"

FAST=0
case "${1:-}" in
  "") ;;
  --fast) FAST=1 ;;
  *) echo "Aufruf: $0 [--fast]" >&2; exit 2 ;;
esac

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

if [[ "$FAST" -eq 1 ]]; then
  echo "[quality-gate] cargo clippy --workspace --all-targets --locked -- -D warnings"
  cargo clippy --workspace --all-targets --locked -- -D warnings
  echo "[quality-gate] OK (fast: ohne Tests)"
  exit 0
fi

# Alle Schritte wählen --workspace, auch wenn nur die App gemeint ist: Mit `-p xbabel-app`
# löst Cargo andere Features der Abhängigkeiten auf und baut GPUI und matrix-sdk noch einmal.
echo "[quality-gate] cargo test --workspace --locked"
cargo test --workspace --locked

# Das Binary liegt schon da: Die Integrationstests der App-Crate bauen es mit.
echo "[quality-gate] xbabel-app --check"
"${CARGO_TARGET_DIR:-$ROOT/target}/debug/xbabel-app" --check

echo "[quality-gate] cargo clippy --workspace --all-targets --locked -- -D warnings"
cargo clippy --workspace --all-targets --locked -- -D warnings

# Die Dev-Fixtures (Feature `screenshot-fixtures`) sind nicht im Workspace-Lauf; ihre
# Tests und Lints laufen hier einmal mit dem Feature; nur die App-Crate kennt es.
echo "[quality-gate] cargo test --workspace --features xbabel-app/screenshot-fixtures (dev fixtures)"
cargo test --workspace --locked --bins --features xbabel-app/screenshot-fixtures -- screenshot_fixture screen_state

echo "[quality-gate] cargo clippy --workspace --features xbabel-app/screenshot-fixtures -- -D warnings"
cargo clippy --workspace --all-targets --locked --features xbabel-app/screenshot-fixtures -- -D warnings

echo "[quality-gate] OK"
