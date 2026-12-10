#!/usr/bin/env bash
# Zweck: Beweist auf Fixtures, dass der Guardrail die Dev-Fixtures (`screenshot-fixtures`)
#        in PKGBUILD, Release-Workflow und Default-Features der App-Crate findet, und dass
#        der echte Baum sauber ist.
# Aufruf: ./scripts/test-guardrail-dev-fixtures.sh
set -euo pipefail

export PATH="/usr/bin:/bin:/usr/local/bin:/usr/sbin:/sbin:${PATH:-}"

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
# shellcheck source=scripts/lib/dev-fixtures-off.sh
source "$ROOT/scripts/lib/dev-fixtures-off.sh"

tmpdir="$(mktemp -d)"
trap 'rm -rf "$tmpdir"' EXIT

expect_hit() {
  local label="$1" root="$2"
  if [[ -z "$(dev_fixtures_release_hits "$root")" ]]; then
    echo "expected a hit for $label" >&2
    exit 1
  fi
}

# --- PKGBUILD mit dem Feature ---------------------------------------------------
pkg="$tmpdir/pkg"
mkdir -p "$pkg/packaging/arch"
printf '%s\n' '  cargo build --release --frozen -p xbabel-app --features screenshot-fixtures' \
  >"$pkg/packaging/arch/PKGBUILD"
expect_hit "PKGBUILD" "$pkg"

# --- Release-Workflow mit allen Features -----------------------------------------
rel="$tmpdir/rel"
mkdir -p "$rel/.forgejo/workflows"
printf '%s\n' '        run: cargo build --release --all-features' >"$rel/.forgejo/workflows/release.yml"
expect_hit "release workflow" "$rel"

# --- Default-Features der App-Crate ---------------------------------------------
app="$tmpdir/app"
mkdir -p "$app/crates/xbabel-app"
printf '%s\n' '[package]' 'name = "xbabel-app"' '' '[features]' \
  'default = ["screenshot-fixtures"]' 'screenshot-fixtures = []' \
  >"$app/crates/xbabel-app/Cargo.toml"
expect_hit "default features" "$app"

# --- Feature nur deklariert: kein Treffer ---------------------------------------
declared="$tmpdir/declared"
mkdir -p "$declared/crates/xbabel-app"
printf '%s\n' '[features]' 'default = []' 'screenshot-fixtures = []' \
  >"$declared/crates/xbabel-app/Cargo.toml"
if [[ -n "$(dev_fixtures_release_hits "$declared")" ]]; then
  echo "a declared but not default feature must pass" >&2
  exit 1
fi

# --- Echter Baum ----------------------------------------------------------------
if [[ -n "$(dev_fixtures_release_hits "$ROOT")" ]]; then
  echo "the real tree turns the dev fixtures on:" >&2
  dev_fixtures_release_hits "$ROOT" >&2
  exit 1
fi

echo "[test-guardrail-dev-fixtures] OK"
