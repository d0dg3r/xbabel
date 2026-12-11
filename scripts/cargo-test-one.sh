#!/usr/bin/env bash
# Zweck: Ein Rot/Grün-Zyklus für genau einen Test. Exit 0 von cargo bei
#        einem Filter, der nichts trifft, gilt hier als Fehlschlag.
# Aufruf: ./scripts/cargo-test-one.sh <crate> <test>
#         ./scripts/cargo-test-one.sh --check-log <datei>       # nur die Ausgabe prüfen
#         ./scripts/cargo-test-one.sh --target-args <crate> <test>  # nur das gewählte Ziel zeigen
#         XBABEL_TEST_VERBOSE=1 ./scripts/cargo-test-one.sh …  # volle cargo-Ausgabe
#         XBABEL_TEST_FEATURES=screenshot-fixtures ./scripts/cargo-test-one.sh …  # mit Cargo-Feature
# Ausgabe: nur der getroffene Test, Panics, left/right, Ergebnis-Zeilen mit Treffern und
#          Kompilierfehler. Jedes Test-Binary ohne Treffer schweigt.
# Kontext: .agents/skills/tdd/SKILL.md — das Workspace-Gate bleibt quality-gate.sh.
#          Gebaut wird nur das Ziel, in dem der Test steht: `cargo test -p xbabel-app` baute
#          sonst die 140k Zeilen zweimal (Programm für tests/mcp_cli.rs + Test-Binary).
set -euo pipefail

export PATH="/usr/bin:/bin:/usr/local/bin:/usr/sbin:/sbin:${PATH:-}"

SCRIPT_ROOT="$(cd "$(dirname "$0")/.." && pwd)"
# XBABEL_TEST_ONE_ROOT / XBABEL_CARGO_BIN: nur für scripts/test-cargo-test-one.sh.
ROOT="${XBABEL_TEST_ONE_ROOT:-$SCRIPT_ROOT}"
CARGO="${XBABEL_CARGO_BIN:-cargo}"

judge() {
  local log="$1"
  if grep -E 'test result: ok\. [1-9][0-9]* passed' "$log" >/dev/null; then
    return 0
  fi
  echo "[cargo-test-one] filter matched no test (cargo exit 0 is not green)" >&2
  echo "[cargo-test-one] the name must be the full test path, e.g. profile_lock::tests::<fn>" >&2
  return 1
}

# --- Ziel finden -------------------------------------------------------------
# Verzeichnis der Crate mit diesem Paketnamen (eigene Crates und Teams Engine).
crate_dir() {
  local want="$1" manifest name
  shopt -s nullglob
  for manifest in "$ROOT"/crates/*/Cargo.toml "$ROOT"/vendor/teams-engine/crates/*/Cargo.toml; do
    name="$(sed -n 's/^name *= *"\(.*\)"$/\1/p' "$manifest" | head -n 1)"
    if [[ "$name" == "$want" ]]; then
      dirname "$manifest"
      shopt -u nullglob
      return 0
    fi
  done
  shopt -u nullglob
  return 1
}

# Gibt die cargo-Zielargumente aus (--lib, --bins, --test <datei>) oder nichts.
# Nichts heisst: alle Ziele wie früher. So bei unklarer Lage (Hilfsmodul unter tests/,
# mehrere Fundstellen, nicht gefunden).
target_args() {
  local crate="$1" name="$2" fn dir rel sub
  fn="${name##*::}"
  [[ "$fn" =~ ^[A-Za-z_][A-Za-z0-9_]*$ ]] || return 0
  dir="$(crate_dir "$crate")" || return 0
  local -a hits=()
  mapfile -t hits < <(grep -rlE "\\bfn ${fn}\\b" "$dir/src" "$dir/tests" 2>/dev/null || true)
  [[ "${#hits[@]}" -eq 1 ]] || return 0
  rel="${hits[0]#"$dir"/}"
  case "$rel" in
    tests/*/*)
      sub="${rel#tests/}"
      sub="${sub%%/*}"
      [[ -f "$dir/tests/$sub/main.rs" ]] && printf -- '--test %s' "$sub"
      ;;
    tests/*.rs)
      sub="${rel#tests/}"
      printf -- '--test %s' "${sub%.rs}"
      ;;
    src/main.rs | src/bin/*)
      printf -- '--bins'
      ;;
    src/*)
      if [[ -f "$dir/src/lib.rs" ]]; then
        printf -- '--lib'
      elif [[ -f "$dir/src/main.rs" ]]; then
        printf -- '--bins'
      fi
      ;;
  esac
  return 0
}

if [[ "${1:-}" == "--check-log" ]]; then
  judge "${2:?log path}"
  exit $?
fi

if [[ "${1:-}" == "--target-args" ]]; then
  [[ $# -eq 3 ]] || { echo "usage: ./scripts/cargo-test-one.sh --target-args <crate> <test>" >&2; exit 2; }
  target_args "$2" "$3"
  exit 0
fi

if [[ $# -ne 2 ]]; then
  echo "usage: ./scripts/cargo-test-one.sh <crate> <test>" >&2
  exit 2
fi

cd "$ROOT"

# shellcheck source=scripts/lib/cargo-lock.sh
source "$SCRIPT_ROOT/scripts/lib/cargo-lock.sh"
xbabel_cargo_lock cargo-test-one

crate="$1"
name="$2"
log="$(mktemp)"
trap 'rm -f "$log"' EXIT

# --- Ein Lauf: cargo test mit optionalem Ziel --------------------------------
run_cargo() {
  # Ein Feature-Test (z. B. die Dev-Fixtures) braucht `--features`; ohne Variable keiner.
  if [[ -n "${XBABEL_TEST_FEATURES:-}" ]]; then
    set -- --features "$XBABEL_TEST_FEATURES" "$@"
  fi
  set +e
  if [[ "${XBABEL_TEST_VERBOSE:-0}" == "1" ]]; then
    "$CARGO" test --locked -p "$crate" "$@" -- "$name" --exact 2>&1 | tee "$log"
    cargo_code="${PIPESTATUS[0]}"
  else
    "$CARGO" test --locked -p "$crate" "$@" -- "$name" --exact >"$log" 2>&1
    cargo_code=$?
    # Kompilierfehler: die error-Blöcke. Sonst: was der Filter getroffen hat.
    if ! grep -q '^test result:' "$log"; then
      grep -E -A12 '^error(\[E[0-9]+\])?:' "$log" | head -80
    fi
    grep -E '^test .+ \.\.\. |panicked at|^assertion|^  left:|^ right:|^---- |test result: .*([1-9][0-9]* passed|[1-9][0-9]* failed)' "$log"
  fi
  set -e
}

read -r -a target <<<"$(target_args "$crate" "$name")"
run_cargo "${target[@]+"${target[@]}"}"

if [[ "$cargo_code" -ne 0 ]]; then
  exit "$cargo_code"
fi
# Das gewählte Ziel traf nichts (z. B. Modul des Programms in einer Crate mit lib.rs):
# einmal mit allen Zielen wiederholen, statt fälschlich rot zu melden.
if [[ "${#target[@]}" -gt 0 ]] && ! judge "$log" 2>/dev/null; then
  echo "[cargo-test-one] ${target[*]} matched no test; retrying all targets" >&2
  run_cargo
  if [[ "$cargo_code" -ne 0 ]]; then
    exit "$cargo_code"
  fi
fi
judge "$log"
