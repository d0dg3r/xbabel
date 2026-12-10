#!/usr/bin/env bash
# Zweck: Testet sweep-tree.sh auf einem Wegwerf-Repository mit erfundener Ersetzungsliste.
# Aufruf: ./scripts/dev/public-release/test-sweep-tree.sh
# Kontext: ADR-0037 / docs/specs/public-release (Ticket 01). Nie mit der echten Liste.
set -euo pipefail

export PATH="/usr/bin:/bin:/usr/local/bin:/usr/sbin:/sbin:${PATH:-}"

HERE="$(cd "$(dirname "$0")" && pwd)"
SCRIPT="$HERE/sweep-tree.sh"

tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

fail() { echo "[test-sweep-tree] FAIL: $*" >&2; exit 1; }

# Erfundene Adressen, zur Laufzeit zusammengesetzt (kein Adressmuster im Quelltext).
at='@'
addr_a="pat.sample${at}made-up-corp.test"
addr_b="kim${at}other-made-up.test"

list="$tmp/list/replacements.txt"
mkdir -p "$tmp/list"
{
  echo "${addr_a}==>pat${at}example.com"
  echo "Pat Sample==>Pat Example"
  echo "regex:kim${at}other-made-up\\.[a-z]+==>kim${at}example.org"
} >"$list"

repo="$tmp/repo"
git init -q -b main "$repo"
mkdir -p "$repo/fixtures"
printf '{"from":"Pat Sample <%s>","to":"%s"}\n' "$addr_a" "$addr_b" >"$repo/fixtures/mail.json"
printf 'bin\0%s\n' "$addr_a" >"$repo/fixtures/blob.bin"
printf '%s\n' "untouched" >"$repo/plain.txt"
git -C "$repo" add -A
git -C "$repo" -c user.name=t -c user.email="t${at}example.com" commit -qm init
printf '%s\n' "$addr_a" >"$repo/untracked.txt"

# --- 1) Liste im Repository wird mit einer klaren Zeile abgelehnt ---
cp "$list" "$repo/inside.txt"
if err="$("$SCRIPT" "$repo/inside.txt" "$repo" 2>&1)"; then
  fail "list inside the repository was accepted"
fi
[[ "$(wc -l <<<"$err")" -eq 1 ]] || fail "refusal is not one line: $err"
grep -q 'inside the repository' <<<"$err" || fail "refusal does not say why: $err"
rm "$repo/inside.txt"

# --- 2) Getrackte Textdateien werden ersetzt (Literal und Regex) ---
"$SCRIPT" "$list" "$repo" >"$tmp/out.txt" 2>&1 || fail "sweep failed: $(cat "$tmp/out.txt")"
expected="{\"from\":\"Pat Example <pat${at}example.com>\",\"to\":\"kim${at}example.org\"}"
[[ "$(cat "$repo/fixtures/mail.json")" == "$expected" ]] \
  || fail "fixture not rewritten: $(cat "$repo/fixtures/mail.json")"

# --- 3) Binärdateien, ungetrackte und unbetroffene Dateien bleiben ---
grep -aq "$addr_a" "$repo/fixtures/blob.bin" || fail "binary file was rewritten"
grep -q "$addr_a" "$repo/untracked.txt" || fail "untracked file was rewritten"
[[ "$(git -C "$repo" status --short)" == $' M fixtures/mail.json\n?? untracked.txt' ]] \
  || fail "unexpected changes: $(git -C "$repo" status --short)"

# --- 4) Ausgabe nennt Zahlen, nie die Liste ---
grep -q '1 file' "$tmp/out.txt" || fail "summary missing: $(cat "$tmp/out.txt")"
if grep -q "$addr_a\|made-up-corp\|other-made-up" "$tmp/out.txt"; then
  fail "output leaks a left-hand side"
fi

echo "[test-sweep-tree] OK"
