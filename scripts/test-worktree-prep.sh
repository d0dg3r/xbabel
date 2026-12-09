#!/usr/bin/env bash
# Zweck: worktree-prep.sh befüllt ein neues Cargo-Verzeichnis aus einem vorhandenen,
#        damit ein neuer Worktree die Abhängigkeiten nicht kalt neu baut.
# Aufruf: ./scripts/test-worktree-prep.sh
# Kontext: Wegwerf-Git-Repo unter ~/.cache (nicht /tmp: worktree-prep verlangt 20 GB frei
#          auf dem Dateisystem des Repos, tmpfs hat das oft nicht).
set -euo pipefail

export PATH="/usr/bin:/bin:/usr/local/bin:/usr/sbin:/sbin:${PATH:-}"

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
PREP="$ROOT/scripts/worktree-prep.sh"

base="${XDG_CACHE_HOME:-$HOME/.cache}"
mkdir -p "$base"
tmp="$(mktemp -d "$base/xbabel-test-prep.XXXXXX")"
trap 'rm -rf "$tmp"' EXIT

export XBABEL_CARGO_LOCK_FILE="$tmp/cargo.lock"
unset XBABEL_TARGET_SEED

fail() {
  echo "[test-worktree-prep] FAIL: $*" >&2
  exit 1
}

# --- Wegwerf-Repo: main + Branch-Worktrees ---------------------------------
repo="$tmp/repo"
git init -q -b main "$repo"
git -C "$repo" -c user.name=t -c user.email=t@t commit -q --allow-empty -m init
git -C "$repo" branch feat/foo
git -C "$repo" branch ticket/foo-03
git -C "$repo" branch chore/bar
git -C "$repo" branch chore/empty
git -C "$repo" worktree add -q "$tmp/ticket" ticket/foo-03
git -C "$repo" worktree add -q "$tmp/chore" chore/bar
git -C "$repo" worktree add -q "$tmp/empty" chore/empty

shared="$repo/target-shared"

# Ein vorhandenes Cargo-Verzeichnis mit einer Artefakt-Datei und dem Build-Stempel.
fake_target() {
  local dir="$1" marker="$2" stamp="$3"
  mkdir -p "$dir/debug/deps"
  printf '%s\n' "$marker" >"$dir/debug/deps/libdep.rlib"
  : >"$dir/debug/.cargo-lock"
  touch -d "$stamp" "$dir/debug/.cargo-lock"
}

prep() {
  (cd "$1" && "$PREP" 2>"$tmp/stderr")
}

# --- 1) Ein Ticket-Worktree erbt vom feat/<slug>-Verzeichnis -----------------
fake_target "$shared/feat-foo" from-feat "2026-01-01 10:00"
fake_target "$shared/other" from-other "2026-06-01 10:00"
prep "$tmp/ticket" >/dev/null
[[ "$(cat "$shared/ticket-foo-03/debug/deps/libdep.rlib" 2>/dev/null)" == from-feat ]] \
  || fail "ticket/foo-03 was not seeded from target-shared/feat-foo"
grep -q 'seeded from' "$tmp/stderr" || fail "prep did not say where it seeded from"

# --- 2) Ein vorhandenes Verzeichnis wird nie überschrieben -------------------
printf 'own\n' >"$shared/ticket-foo-03/debug/deps/libdep.rlib"
prep "$tmp/ticket" >/dev/null
[[ "$(cat "$shared/ticket-foo-03/debug/deps/libdep.rlib")" == own ]] \
  || fail "an existing cargo dir was overwritten"

# --- 3) Sonst: das zuletzt gebaute Verzeichnis --------------------------------
prep "$tmp/chore" >/dev/null
[[ "$(cat "$shared/chore-bar/debug/deps/libdep.rlib" 2>/dev/null)" == from-other ]] \
  || fail "chore/bar was not seeded from the most recently built dir"

# --- 4) XBABEL_TARGET_SEED wählt die Quelle ausdrücklich ----------------------
rm -rf "$shared/chore-bar"
XBABEL_TARGET_SEED="$shared/feat-foo" prep "$tmp/chore" >/dev/null
[[ "$(cat "$shared/chore-bar/debug/deps/libdep.rlib" 2>/dev/null)" == from-feat ]] \
  || fail "XBABEL_TARGET_SEED was ignored"

# --- 5) XBABEL_TARGET_SEED=none: leer anfangen -------------------------------
rm -rf "$shared/chore-bar"
XBABEL_TARGET_SEED=none prep "$tmp/chore" >/dev/null
[[ -d "$shared/chore-bar" && -z "$(ls -A "$shared/chore-bar")" ]] \
  || fail "XBABEL_TARGET_SEED=none did not leave an empty cargo dir"

# --- 6) Ohne gebautes Verzeichnis: leer, Exit 0 ------------------------------
rm -rf "$shared"
out="$(prep "$tmp/empty")" || fail "prep failed without any seed candidate"
[[ "$out" == "export CARGO_TARGET_DIR="* ]] || fail "stdout is not one export line: $out"
[[ -z "$(ls -A "$shared/chore-empty")" ]] || fail "cargo dir is not empty without a seed"

echo "[test-worktree-prep] OK"
