#!/usr/bin/env bash
# Zweck: Ein Rot/Grün-Zyklus für genau einen Test. Exit 0 von cargo bei
#        einem Filter, der nichts trifft, gilt hier als Fehlschlag.
# Aufruf: ./scripts/cargo-test-one.sh <crate> <test>
#         ./scripts/cargo-test-one.sh --check-log <datei>   # nur die Ausgabe prüfen
#         XBABEL_TEST_VERBOSE=1 ./scripts/cargo-test-one.sh …  # volle cargo-Ausgabe
# Ausgabe: nur der getroffene Test, Panics, left/right, Ergebnis-Zeilen mit Treffern und
#          Kompilierfehler. Jedes Test-Binary ohne Treffer schweigt.
# Kontext: .agents/skills/tdd/SKILL.md — das Workspace-Gate bleibt quality-gate.sh.
set -euo pipefail

export PATH="/usr/bin:/bin:/usr/local/bin:/usr/sbin:/sbin:${PATH:-}"

judge() {
  local log="$1"
  if grep -E 'test result: ok\. [1-9][0-9]* passed' "$log" >/dev/null; then
    return 0
  fi
  echo "[cargo-test-one] filter matched no test (cargo exit 0 is not green)" >&2
  return 1
}

if [[ "${1:-}" == "--check-log" ]]; then
  judge "${2:?log path}"
  exit $?
fi

if [[ $# -ne 2 ]]; then
  echo "usage: ./scripts/cargo-test-one.sh <crate> <test>" >&2
  exit 2
fi

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

# shellcheck source=scripts/lib/cargo-lock.sh
source "$ROOT/scripts/lib/cargo-lock.sh"
xbabel_cargo_lock cargo-test-one

crate="$1"
name="$2"
log="$(mktemp)"
trap 'rm -f "$log"' EXIT

set +e
if [[ "${XBABEL_TEST_VERBOSE:-0}" == "1" ]]; then
  cargo test --locked -p "$crate" -- "$name" -- --exact 2>&1 | tee "$log"
  cargo_code="${PIPESTATUS[0]}"
else
  cargo test --locked -p "$crate" -- "$name" -- --exact >"$log" 2>&1
  cargo_code=$?
  # Kompilierfehler: die error-Blöcke. Sonst: was der Filter getroffen hat.
  if ! grep -q '^test result:' "$log"; then
    grep -E -A12 '^error(\[E[0-9]+\])?:' "$log" | head -80
  fi
  grep -E '^test .+ \.\.\. |panicked at|^assertion|^  left:|^ right:|^---- |test result: .*([1-9][0-9]* passed|[1-9][0-9]* failed)' "$log"
fi
set -e

if [[ "$cargo_code" -ne 0 ]]; then
  exit "$cargo_code"
fi
judge "$log"
