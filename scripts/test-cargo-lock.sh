#!/usr/bin/env bash
# Zwei Prozesse mit dem xbabel-Cargo-Schloss dürfen den kritischen Abschnitt nicht teilen.
set -euo pipefail

export PATH="/usr/bin:/bin:/usr/local/bin:/usr/sbin:/sbin:${PATH:-}"

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
# shellcheck source=scripts/lib/cargo-lock.sh
source "$ROOT/scripts/lib/cargo-lock.sh"

tmpdir="$(mktemp -d)"
trap 'rm -rf "$tmpdir"' EXIT

export XBABEL_CARGO_LOCK_FILE="$tmpdir/cargo.lock"

(
  xbabel_cargo_lock "lock-a"
  printf 'held\n' >"$tmpdir/holder"
  sleep 1
  printf 'released\n' >"$tmpdir/holder"
) &
holder_pid=$!

for _ in $(seq 1 50); do
  [[ -f "$tmpdir/holder" ]] && break
  sleep 0.05
done

if [[ ! -f "$tmpdir/holder" ]]; then
  echo "first process did not take the cargo lock" >&2
  exit 1
fi

(
  xbabel_cargo_lock "lock-b"
  printf 'entered\n' >"$tmpdir/second"
) &
second_pid=$!

sleep 0.4

if [[ -f "$tmpdir/second" ]]; then
  echo "second process entered while the cargo lock was held" >&2
  wait "$holder_pid" "$second_pid"
  exit 1
fi

wait "$holder_pid" "$second_pid"

if [[ "$(cat "$tmpdir/holder")" != "released" ]]; then
  echo "first process did not release the cargo lock" >&2
  exit 1
fi

if [[ "$(cat "$tmpdir/second")" != "entered" ]]; then
  echo "second process did not enter after the cargo lock was released" >&2
  exit 1
fi

echo "[test-cargo-lock] OK"
