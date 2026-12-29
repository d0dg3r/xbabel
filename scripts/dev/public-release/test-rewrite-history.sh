#!/usr/bin/env bash
# Zweck: Testet rewrite-history.sh auf einem Wegwerf-Repository mit erfundener Ersetzungsliste.
# Aufruf: ./scripts/dev/public-release/test-rewrite-history.sh
# Kontext: ADR-0037 / docs/specs/public-release (Ticket 04). Nie gegen das echte Repo.
set -euo pipefail

export PATH="/usr/bin:/bin:/usr/local/bin:/usr/sbin:/sbin:${PATH:-}"

HERE="$(cd "$(dirname "$0")" && pwd)"
SCRIPT="$HERE/rewrite-history.sh"
NOREPLY="d0dg3r <5613114+d0dg3r@users.noreply.github.com>"

tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

fail() { echo "[test-rewrite-history] FAIL: $*" >&2; exit 1; }

# Erfundene Adressen, zur Laufzeit zusammengesetzt (kein Adressmuster im Quelltext).
domain="made-up-corp"
addr_a="pat.sample@${domain}.test"
addr_b="kim.sample@${domain}.test"
name_a="Pat Sample"
name_b="Kim Sample"

list="$tmp/list/replacements.txt"
mkdir -p "$tmp/list"
{
  echo "${addr_a}==>pat@example.com"
  echo "${addr_b}==>kim@example.com"
  echo "${name_a}==>Pat Example"
  echo "${name_b}==>Kim Example"
  # Eine glob:-Regel, die git-filter-repo wirklich ersetzt: die Abschlussprüfung lässt sie durch.
  echo "glob:cc: Kim*==>cc: someone"
} >"$list"

# Wegwerf-Quelle: zwei Commits auf main mit Adressen in Inhalt und Autor,
# dazu ein Nebenzweig, der nicht in das Ergebnis darf.
src="$tmp/src"
git init -q -b main "$src"
# Der Owner ist die Identität, mit der im Quell-Repository committet wird.
git -C "$src" config user.name "$name_a"
git -C "$src" config user.email "$addr_a"
commit_as() {
  local name="$1" email="$2" msg="$3"
  GIT_AUTHOR_NAME="$name" GIT_AUTHOR_EMAIL="$email" \
    GIT_COMMITTER_NAME="$name" GIT_COMMITTER_EMAIL="$email" \
    git -C "$src" commit -q -m "$msg"
}
echo "contact: ${name_a} <${addr_a}>" >"$src/fixture.txt"
git -C "$src" add fixture.txt
commit_as "$name_a" "$addr_a" "first"
echo "cc: ${name_b} <${addr_b}>" >>"$src/fixture.txt"
git -C "$src" add fixture.txt
commit_as "$name_a" "$addr_a" "second, reviewed by ${name_a}"
# Übernommener Upstream-Commit: fremder Autor, dazu Mitautoren im Trailer.
helper_name="Robin Upstream" helper_addr="robin@${domain}-upstream.test"
other_name="Lee Coauthor" other_addr="lee@${domain}-upstream.test"
login_addr="42+robin@users.noreply.github.com"
bot_addr="noreply@$(printf 'github').com"
echo "upstream" >"$src/upstream.txt"
git -C "$src" add upstream.txt
GIT_AUTHOR_NAME="$helper_name" GIT_AUTHOR_EMAIL="$helper_addr" \
  GIT_COMMITTER_NAME="GitHub" GIT_COMMITTER_EMAIL="$bot_addr" \
  git -C "$src" commit -q -m "third, from upstream" -m "Co-authored-by: ${other_name} <${other_addr}>
Co-authored-by: Robin <${login_addr}>
Co-authored-by: ${helper_name} <${helper_addr}>"
git -C "$src" checkout -q -b side
echo "side work" >"$src/side.txt"
git -C "$src" add side.txt
commit_as "$name_a" "$addr_a" "side only"
git -C "$src" checkout -q main

# Zustand der Quelle vor allen Läufen: Refs, HEAD, Arbeitsbaum, Konfiguration.
source_state() {
  git -C "$src" for-each-ref --format='%(refname) %(objectname)'
  git -C "$src" symbolic-ref HEAD
  git -C "$src" status --porcelain --untracked-files=all
  git -C "$src" config --list --local
  sha256sum "$src/fixture.txt"
}
before="$(source_state)"

# --- Lauf: Ersetzungen, Noreply-Identität, Commit-Anzahl ---
out="$tmp/out"
"$SCRIPT" "$list" "$src" "$out" >"$tmp/run.log" 2>&1 || { cat "$tmp/run.log" >&2; fail "script failed on clean input"; }

# In eine Datei statt Pipe: grep -q in einer pipefail-Pipe kann durch SIGPIPE falsch negativ werden.
git -C "$out" log -p --all --format=fuller >"$tmp/history.txt"
for lhs in "$addr_a" "$addr_b" "$name_a" "$name_b" "$helper_addr" "$other_addr"; do
  if grep -qF -- "$lhs" "$tmp/history.txt"; then
    fail "a left-hand side survived the rewrite"
  fi
done

# --- Der Owner wird zur Noreply-Identität; fremde Autoren behalten ihren Namen ---
owner_idents="$(git -C "$out" log --all --grep=upstream --invert-grep --format='%an <%ae>%n%cn <%ce>' | sort -u)"
[[ "$owner_idents" == "$NOREPLY" ]] || fail "owner commits are not all noreply: $owner_idents"
third="$(git -C "$out" log --all --grep='third, from upstream' --format='%an|%ae|%cn|%ce')"
[[ "$third" == "${helper_name}|contributor-"*"@example.com|GitHub|${bot_addr}" ]] \
  || fail "a third-party author lost the credit or kept the address: $third"
third_addr="$(cut -d'|' -f2 <<<"$third")"
body="$(git -C "$out" log --all --grep='third, from upstream' --format=%B)"
grep -qF "Co-authored-by: ${helper_name} <${third_addr}>" <<<"$body" || fail "author and trailer address differ: $body"
grep -qE "Co-authored-by: ${other_name} <contributor-[0-9]+@example.com>" <<<"$body" || fail "co-author not neutralised: $body"
grep -qF "<${login_addr}>" <<<"$body" || fail "a GitHub noreply address was changed: $body"

count="$(git -C "$out" rev-list --count --all)"
[[ "$count" == 3 ]] || fail "expected 3 commits, got $count"

# --- Nur main: der Nebenzweig und sein Commit fehlen ---
refs="$(git -C "$out" for-each-ref --format='%(refname)')"
[[ "$refs" == "refs/heads/main" ]] || fail "expected only refs/heads/main, got: $refs"
if grep -qx "side only" <<<"$(git -C "$out" log --all --format=%s)"; then
  fail "side branch commit leaked into the result"
fi

# --- Liste im Quell-Repository: eine klare Zeile, Exit != 0, kein Ziel ---
# expect_refusal <log> <ziel> <befehl…>: genau eine Ausgabezeile, Exit != 0, kein Ziel angelegt.
expect_refusal() {
  local log="$1" dest="$2"; shift 2
  if "$@" >"$log" 2>&1; then fail "expected refusal, script succeeded: $*"; fi
  [[ "$(wc -l <"$log")" -eq 1 ]] || { cat "$log" >&2; fail "expected exactly one output line"; }
  [[ ! -e "$dest" ]] || fail "target was created despite refusal"
}
cp "$list" "$src/replacements.txt"
expect_refusal "$tmp/inside.log" "$tmp/out-inside" "$SCRIPT" "$src/replacements.txt" "$src" "$tmp/out-inside"
grep -q "inside the source repository" "$tmp/inside.log" || fail "refusal line does not name the cause"
rm "$src/replacements.txt"

# --- Fehlendes git-filter-repo: eine klare Zeile, Exit != 0, kein Ziel ---
expect_refusal "$tmp/missing.log" "$tmp/out-missing" \
  env XBABEL_GIT_FILTER_REPO="$tmp/no-such-git-filter-repo" "$SCRIPT" "$list" "$src" "$tmp/out-missing"
grep -q "git-filter-repo" "$tmp/missing.log" || fail "refusal line does not name git-filter-repo"

# --- Glob-Regel, deren Treffer übrig bleibt: Prüfung schlägt an ---
# Ein git-filter-repo, das nichts tut, lässt jeden Treffer stehen. Die Liste hat nur eine
# glob:-Regel; die Abschlussprüfung muss sie trotzdem melden (Zeilennummer, nie Inhalt).
noop="$tmp/noop-filter-repo"
printf '#!/usr/bin/env bash\nexit 0\n' >"$noop"
chmod +x "$noop"
glob_list="$tmp/list/glob-only.txt"
echo "glob:${name_a%% *}*${domain}.test==>someone@example.com" >"$glob_list"
if XBABEL_GIT_FILTER_REPO="$noop" "$SCRIPT" "$glob_list" "$src" "$tmp/out-glob" >"$tmp/glob.log" 2>&1; then
  cat "$tmp/glob.log" >&2
  fail "a surviving glob match passed the final check"
fi
grep -q "list line 1 still in history" "$tmp/glob.log" || { cat "$tmp/glob.log" >&2; fail "glob leftover not reported by line number"; }
if grep -qF -- "$domain" "$tmp/glob.log"; then fail "the glob rule leaked into the output"; fi

# --- Owner-Adresse, die in der Historie nicht vorkommt: ablehnen, sonst bliebe sein Name stehen ---
if XBABEL_OWNER_EMAIL="nobody@example.org" "$SCRIPT" "$list" "$src" "$tmp/out-owner" >"$tmp/owner.log" 2>&1; then
  fail "an owner address without commits was accepted"
fi
grep -q "owner address" "$tmp/owner.log" || { cat "$tmp/owner.log" >&2; fail "refusal does not name the owner address"; }

# --- Quelle nach allen Läufen unverändert ---
[[ "$(source_state)" == "$before" ]] || fail "source repository changed"

echo "[test-rewrite-history] OK"
