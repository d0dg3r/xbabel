#!/usr/bin/env bash
# Zweck: Beweist die E-Mail-Guardrail (docs/specs/public-release, Ticket 01) an einem
#        Scratch-Repository: fremde Domain fällt durch; example.*, GitHub-Noreply und
#        Allowlist-Einträge gehen durch; Binärdateien werden übersprungen.
# Aufruf: ./scripts/test-guardrail-emails.sh
# Kontext: Adressen werden zur Laufzeit zusammengesetzt, damit diese Datei selbst die
#          Guardrail nicht auslöst.
set -euo pipefail

export PATH="/usr/bin:/bin:/usr/local/bin:/usr/sbin:/sbin:${PATH:-}"

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
# shellcheck source=scripts/lib/email-guard.sh
source "$ROOT/scripts/lib/email-guard.sh"

tmpdir="$(mktemp -d)"
trap 'rm -rf "$tmpdir"' EXIT

fail() { echo "[test-guardrail-emails] FAIL: $*" >&2; exit 1; }
at='@'

# --- Scratch-Repository: nur getrackte Dateien zählen ---
repo="$tmpdir/repo"
mkdir -p "$repo"
git -C "$repo" init -q
allow="$tmpdir/emails.txt"
printf '%s\n' "# address  # reason" "kept${at}upstream.invalid  # upstream author in a vendored manifest" >"$allow"

scan() {
  git -C "$repo" add -A
  email_guard_hits "$repo" "$allow"
}

# --- 1) Fremde Domain fällt durch ---
printf 'author = "pat%snotallowed.invalid"\n' "$at" >"$repo/fixture.toml"
hits="$(scan)"
grep -q 'fixture.toml' <<<"$hits" || fail "non-example address not reported"
rm "$repo/fixture.toml"

# --- 2) example.com / Subdomain / GitHub-Noreply gehen durch ---
printf '%s\n' "a${at}example.com" "b${at}mail.example.org" "c${at}example.net" \
  "1+d${at}users.noreply.github.com" >"$repo/ok.md"
hits="$(scan)"
[[ -z "$hits" ]] || fail "example or noreply address reported: $hits"

# --- 3) Allowlist-Eintrag geht durch ---
printf 'by kept%supstream.invalid\n' "$at" >"$repo/vendored.toml"
hits="$(scan)"
[[ -z "$hits" ]] || fail "allowlisted address reported: $hits"

# --- 4) Domain-Eintrag in der Allowlist deckt Subdomains ---
printf '%s\n' "${at}spaces.invalid  # protocol id domain, not a mailbox" >>"$allow"
printf 'id 8:orgid:x%sunq.spaces.invalid\n' "$at" >"$repo/ids.json"
hits="$(scan)"
[[ -z "$hits" ]] || fail "allowlisted domain not honoured: $hits"

# --- 5) Binärdateien werden übersprungen ---
printf 'bin\0pat%snotallowed.invalid\0' "$at" >"$repo/blob.bin"
hits="$(scan)"
[[ -z "$hits" ]] || fail "binary file scanned: $hits"

# --- 6) Ungetrackte Dateien zählen nicht ---
printf 'pat%snotallowed.invalid\n' "$at" >"$repo/untracked.txt"
hits="$(email_guard_hits "$repo" "$allow")"
[[ -z "$hits" ]] || fail "untracked file scanned: $hits"
rm "$repo/untracked.txt"

# --- 7) Allowlist-Zeile ohne Begründung fällt durch ---
printf '%s\n' "bare${at}upstream.invalid" >>"$allow"
hits="$(scan)"
grep -q 'reason' <<<"$hits" || fail "allowlist entry without reason not reported"

echo "[test-guardrail-emails] OK"
