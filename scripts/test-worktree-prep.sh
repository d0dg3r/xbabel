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
for b in feat/foo ticket/foo-03 ticket/foo-04 chore/bar; do
  git -C "$repo" branch "$b"
done
git -C "$repo" worktree add -q "$tmp/ticket" ticket/foo-03
git -C "$repo" worktree add -q "$tmp/ticket4" ticket/foo-04
git -C "$repo" worktree add -q "$tmp/chore" chore/bar

shared="$repo/target-shared"

# Ein vorhandenes Cargo-Verzeichnis mit <n> fertigen Bibliotheken (Cargos neues
# Layout debug/build/<pkg>/<hash>/out/). Jede Datei trägt den Namen der Quelle.
fake_target() {
  local dir="$1" n="$2" i
  for ((i = 1; i <= n; i++)); do
    mkdir -p "$dir/debug/build/dep$i/h/out"
    basename "$dir" >"$dir/debug/build/dep$i/h/out/libdep$i-h.rlib"
  done
  : >"$dir/debug/.cargo-lock"
}

seeded_from() {
  cat "$shared/$1/debug/build/dep1/h/out/libdep1-h.rlib" 2>/dev/null || echo "(leer)"
}

prep() {
  (cd "$1" && "$PREP" 2>"$tmp/stderr")
}

# --- 1) Ticket erbt vom Verzeichnis seines Specs mit den meisten Artefakten ---
# «other» ist grösser, gehört aber zu einem anderen Spec und zählt nicht.
fake_target "$shared/feat-foo" 3
fake_target "$shared/ticket-foo-01" 1
fake_target "$shared/other" 9
prep "$tmp/ticket" >/dev/null
[[ "$(seeded_from ticket-foo-03)" == feat-foo ]] \
  || fail "ticket/foo-03 seeded from $(seeded_from ticket-foo-03), want feat-foo"
grep -q 'seeded from' "$tmp/stderr" || fail "prep did not say where it seeded from"

# --- 2) Ein vorhandenes Verzeichnis wird nie überschrieben -------------------
echo own >"$shared/ticket-foo-03/debug/build/dep1/h/out/libdep1-h.rlib"
prep "$tmp/ticket" >/dev/null
[[ "$(seeded_from ticket-foo-03)" == own ]] || fail "an existing cargo dir was overwritten"

# --- 3) Ein halb gebautes Geschwister verliert gegen ein vollständigeres -----
rm -rf "$shared/feat-foo" "$shared/ticket-foo-03"
fake_target "$shared/ticket-foo-02" 5
prep "$tmp/ticket4" >/dev/null
[[ "$(seeded_from ticket-foo-04)" == ticket-foo-02 ]] \
  || fail "ticket/foo-04 seeded from $(seeded_from ticket-foo-04), want ticket-foo-02"

# --- 4) Kein Verzeichnis desselben Specs: leer, kein fremdes ----------------
out="$(prep "$tmp/chore")" || fail "prep failed without a seed of its own spec"
[[ "$out" == "export CARGO_TARGET_DIR="* ]] || fail "stdout is not one export line: $out"
[[ -z "$(ls -A "$shared/chore-bar")" ]] \
  || fail "chore/bar was seeded from an unrelated dir: $(seeded_from chore-bar)"

# --- 5) XBABEL_TARGET_SEED wählt die Quelle ausdrücklich ----------------------
rm -rf "$shared/chore-bar"
fake_target "$shared/other" 9
XBABEL_TARGET_SEED="$shared/other" prep "$tmp/chore" >/dev/null
[[ "$(seeded_from chore-bar)" == other ]] || fail "XBABEL_TARGET_SEED was ignored"

# --- 6) XBABEL_TARGET_SEED=none: leer anfangen -------------------------------
rm -rf "$shared/ticket-foo-04"
XBABEL_TARGET_SEED=none prep "$tmp/ticket4" >/dev/null
[[ -z "$(ls -A "$shared/ticket-foo-04")" ]] || fail "XBABEL_TARGET_SEED=none did not leave an empty cargo dir"

# --- 7) Viele Worktrees: die Liste ist länger als ein Pipe-Puffer -------------
# Bricht awk nach der ersten Zeile ab, bekommt git SIGPIPE, und mit pipefail
# endet worktree-prep still mit 141. Lange Pfade machen die Liste > 64 KiB.
long="$tmp/$(printf 'w%.0s' {1..150})"
mkdir -p "$long"
for i in $(seq 1 300); do
  git -C "$repo" worktree add -q --detach "$long/wt-$i" 2>/dev/null
done
rm -rf "$shared/chore-bar"
rc=0; out="$(XBABEL_TARGET_SEED=none prep "$tmp/chore")" || rc=$?
[[ $rc -eq 0 ]] || fail "prep exited $rc with a worktree list longer than a pipe buffer"
[[ "$out" == "export CARGO_TARGET_DIR="* ]] || fail "stdout is not one export line with many worktrees: $out"

# --- 7) Aufräumen: verwaist weg, lebend bleibt -------------------------------
git -C "$repo" branch feat/merged
git -C "$repo" branch feat/open
git -C "$repo" -c user.name=t -c user.email=t@t commit -q --allow-empty -m side
git -C "$repo" branch -f feat/open HEAD
git -C "$repo" reset -q --hard HEAD~1
git -C "$repo" branch a/b
git -C "$repo" branch a-b
git -C "$repo" worktree add -q "$tmp/ab1" a/b
git -C "$repo" worktree add -q "$tmp/ab2" a-b
git -C "$repo" worktree add -q --detach "$tmp/det" main
det="detached-$(git -C "$repo" rev-parse --short main)"
sfx() { printf '%s' "$1" | cksum | awk '{print $1}'; }
for d in gone-branch feat-merged feat-open debug "a-b-$(sfx a/b)" "a-b-$(sfx a-b)" "$det" busy; do
  fake_target "$shared/$d" 1
done
env CARGO_TARGET_DIR="$shared/busy" sleep 30 &
busy_pid=$!
prep "$tmp/chore" >/dev/null
kill "$busy_pid" 2>/dev/null || true
for d in gone-branch feat-merged; do
  [[ ! -e "$shared/$d" ]] || fail "orphaned $d was not removed"
  grep -q "removed .*$d" "$tmp/stderr" || fail "prep did not report removing $d"
done
for d in feat-open debug "a-b-$(sfx a/b)" "a-b-$(sfx a-b)" "$det" busy chore-bar; do
  [[ -d "$shared/$d" ]] || fail "$d was removed although it is in use or unmerged"
done

# --- 8) XBABEL_KEEP_TARGET_DIRS=1 lässt alles stehen ------------------------
fake_target "$shared/gone-again" 1
XBABEL_KEEP_TARGET_DIRS=1 prep "$tmp/chore" >/dev/null
[[ -d "$shared/gone-again" ]] || fail "XBABEL_KEEP_TARGET_DIRS=1 did not keep an orphaned dir"

# --- 9) Ein verwaistes Ticket desselben Specs dient erst als Vorlage, dann weg -
git -C "$repo" branch ticket/foo-05
git -C "$repo" worktree add -q "$tmp/ticket5" ticket/foo-05
rm -rf "$shared"/ticket-foo-0[1-4] "$shared/feat-foo"
fake_target "$shared/ticket-foo-01" 4
prep "$tmp/ticket5" >/dev/null
[[ "$(seeded_from ticket-foo-05)" == ticket-foo-01 ]] \
  || fail "ticket/foo-05 seeded from $(seeded_from ticket-foo-05), want the finished ticket-foo-01"
[[ ! -e "$shared/ticket-foo-01" ]] || fail "finished ticket-foo-01 was not removed after seeding"

# --- 10) Kopie wartet, solange Cargo in der Quelle baut ----------------------
# Cargo hält während eines Builds flock auf <dir>/debug/.cargo-lock.
git -C "$repo" branch ticket/foo-06
git -C "$repo" worktree add -q "$tmp/ticket6" ticket/foo-06
fake_target "$shared/ticket-foo-05" 4
flock "$shared/ticket-foo-05/debug/.cargo-lock" sleep 1.5 &
sleep 0.2
started=$(date +%s%N)
prep "$tmp/ticket6" >/dev/null
waited_ms=$(( ($(date +%s%N) - started) / 1000000 ))
[[ "$waited_ms" -ge 1000 ]] || fail "seed copy did not wait for cargo's lock on the source (${waited_ms} ms)"
[[ "$(seeded_from ticket-foo-06)" == ticket-foo-05 ]] || fail "ticket/foo-06 not seeded after the build finished"
wait

# --- 11) Review-Fix- und Buchstaben-Tickets gehören zum Spec ------------------
# ticket/<slug>-review-fix erbt wie ein nummeriertes Ticket; ticket-<slug>-11b
# zählt als Vorlage. ticket-foo-bar-01 gehört zum Spec «foo-bar», nicht zu «foo».
git -C "$repo" branch ticket/foo-review-fix
git -C "$repo" worktree add -q "$tmp/review" ticket/foo-review-fix
rm -rf "$shared"/ticket-foo-* "$shared/feat-foo"
fake_target "$shared/ticket-foo-11b" 6
fake_target "$shared/ticket-foo-bar-01" 9
prep "$tmp/review" >/dev/null
[[ "$(seeded_from ticket-foo-review-fix)" == ticket-foo-11b ]] \
  || fail "ticket/foo-review-fix seeded from $(seeded_from ticket-foo-review-fix), want ticket-foo-11b"

# --- 12) Ticket in feat/<slug> gemergt: Cargo-Dir weg, Worktree bleibt --------
# Aufräumen wartet nicht auf main und nicht auf das Entfernen des Worktrees.
# Ein noch offenes Ticket behält sein Verzeichnis. --clean räumt ohne neuen Build.
git -C "$repo" branch ticket/foo-07
git -C "$repo" worktree add -q "$tmp/ticket7" ticket/foo-07
git -C "$tmp/ticket7" -c user.name=t -c user.email=t@t commit -q --allow-empty -m merged7
git -C "$repo" worktree add -q "$tmp/feat" feat/foo
git -C "$tmp/feat" -c user.name=t -c user.email=t@t merge -q --no-edit ticket/foo-07
mkdir -p "$tmp/feat/docs/specs/foo/issues"
printf '%s\n' '# 07' '' '**Status:** done' >"$tmp/feat/docs/specs/foo/issues/07-merged.md"
printf '%s\n' '# 08' '' '**Status:** ready-for-agent' >"$tmp/feat/docs/specs/foo/issues/08-open.md"
git -C "$tmp/feat" add docs/specs/foo/issues
git -C "$tmp/feat" -c user.name=t -c user.email=t@t commit -q -m 'ticket 07 done'
git -C "$repo" branch ticket/foo-08
git -C "$repo" worktree add -q "$tmp/ticket8" ticket/foo-08
git -C "$tmp/ticket8" -c user.name=t -c user.email=t@t commit -q --allow-empty -m open8
fake_target "$shared/ticket-foo-07" 2
fake_target "$shared/ticket-foo-08" 2
fake_target "$shared/feat-foo" 2
(cd "$tmp/feat" && "$PREP" --clean 2>"$tmp/stderr") || fail "prep --clean failed"
[[ ! -e "$shared/ticket-foo-07" ]] || fail "ticket-foo-07 stayed after merge into feat/foo"
grep -q "removed .*ticket-foo-07" "$tmp/stderr" || fail "prep --clean did not report removing ticket-foo-07"
[[ -d "$shared/ticket-foo-08" ]] || fail "open ticket-foo-08 was removed"
[[ -d "$shared/feat-foo" ]] || fail "feat-foo was removed while the spec is still open"
[[ -d "$tmp/ticket7" ]] || fail "merged ticket worktree was removed"

echo "[test-worktree-prep] OK"
