#!/usr/bin/env bash
# Zweck: Das xbabel-Cargo-Schloss lässt höchstens XBABEL_CARGO_LANES Prozesse
#        (Standard 2) gleichzeitig in den kritischen Abschnitt.
# Aufruf: ./scripts/test-cargo-lock.sh
# Kontext: scripts/lib/cargo-lock.sh; XBABEL_CARGO_LOCK_FILE lenkt auf eine Wegwerf-Datei,
#          damit der Test keinen echten Lauf blockiert.
set -euo pipefail

export PATH="/usr/bin:/bin:/usr/local/bin:/usr/sbin:/sbin:${PATH:-}"

ROOT="$(cd "$(dirname "$0")/.." && pwd)"

tmpdir="$(mktemp -d)"
trap 'rm -rf "$tmpdir"; kill $(jobs -p) 2>/dev/null || true' EXIT

export XBABEL_CARGO_LOCK_FILE="$tmpdir/cargo.lock"

fail() {
  echo "[test-cargo-lock] FAIL: $*" >&2
  exit 1
}

# Hält das Schloss, bis die Datei <name>.go existiert; meldet <name>.in beim Eintritt.
holder() {
  local name="$1"
  (
    # shellcheck source=scripts/lib/cargo-lock.sh
    source "$ROOT/scripts/lib/cargo-lock.sh"
    xbabel_cargo_lock "$name" 2>/dev/null
    : >"$tmpdir/$name.in"
    while [[ ! -f "$tmpdir/$name.go" ]]; do sleep 0.05; done
  ) &
}

wait_for() {
  local f="$1" _
  for _ in $(seq 1 60); do
    [[ -f "$f" ]] && return 0
    sleep 0.05
  done
  return 1
}

# --- 1) Standard: zwei Bahnen, der dritte wartet ----------------------------
unset XBABEL_CARGO_LANES
holder a
holder b
if ! wait_for "$tmpdir/a.in" || ! wait_for "$tmpdir/b.in"; then
  fail "two processes did not hold the lock at once (default is two lanes)"
fi
holder c
sleep 0.5
[[ ! -f "$tmpdir/c.in" ]] || fail "third process entered while both lanes were held"
: >"$tmpdir/a.go"
wait_for "$tmpdir/c.in" || fail "third process did not enter after a lane was released"
: >"$tmpdir/b.go"
: >"$tmpdir/c.go"
wait

# --- 2) XBABEL_CARGO_LANES=1: wieder streng einer ---------------------------
export XBABEL_CARGO_LANES=1
holder d
wait_for "$tmpdir/d.in" || fail "process did not take the single lane"
holder e
sleep 0.5
[[ ! -f "$tmpdir/e.in" ]] || fail "second process entered with XBABEL_CARGO_LANES=1"
: >"$tmpdir/d.go"
wait_for "$tmpdir/e.in" || fail "second process did not enter after release"
: >"$tmpdir/e.go"
wait

# --- 3) Bahn 1 ist die alte Schlossdatei: ältere Skripte sperren mit ---------
flock "$XBABEL_CARGO_LOCK_FILE" sleep 1 &
sleep 0.2
holder f
sleep 0.4
[[ ! -f "$tmpdir/f.in" ]] || fail "lane 1 ignored a holder of the legacy lock file"
wait_for "$tmpdir/f.in" || fail "process did not enter after the legacy holder left"
: >"$tmpdir/f.go"
wait

echo "[test-cargo-lock] OK"
