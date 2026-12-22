#!/usr/bin/env bash
# Zweck: Beweist die Public-README-Guardrail (docs/specs/public-readme, Ticket 03):
#        fehlt der Pitch oder kehrt ein Markenverbot zurueck, faellt der Check durch.
# Aufruf: ./scripts/test-guardrail-public-readme.sh
set -euo pipefail

export PATH="/usr/bin:/bin:/usr/local/bin:/usr/sbin:/sbin:${PATH:-}"

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
# shellcheck source=scripts/lib/public-readme.sh
source "$ROOT/scripts/lib/public-readme.sh"

tmpdir="$(mktemp -d)"
trap 'rm -rf "$tmpdir"' EXIT

fail() { echo "[test-guardrail-public-readme] FAIL: $*" >&2; exit 1; }

PITCH='xbabel is a native Linux desktop hub. Calendars, meetings, calls, chat, and mail sit on one screen, so you can see your day at a glance. It takes the useful slice of each original client. Everything else stays in that client, or becomes a feature request.'

write_ok_readme() {
  local dest="$1"
  cat >"$dest/README.md" <<EOF
$PITCH

Issues and feature requests are welcome without a precondition.

[CONTRIBUTING.md](CONTRIBUTING.md)
[CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md)
EOF
  printf 'ok\n' >"$dest/CONTRIBUTING.md"
  printf 'ok\n' >"$dest/CODE_OF_CONDUCT.md"
}

# --- 1) README without the locked pitch fails ---
nopitch="$tmpdir/nopitch"
mkdir -p "$nopitch"
write_ok_readme "$nopitch"
printf '%s\n' 'xbabel is a desktop app.' >"$nopitch/README.md"
if public_readme_violations "$nopitch" >/dev/null; then
  fail "README without the locked pitch must fail"
fi

# --- 2) README that lists Discord as out of scope fails ---
brand="$tmpdir/brand"
mkdir -p "$brand"
write_ok_readme "$brand"
printf '\n**Out of scope:** Discord.\n' >>"$brand/README.md"
if public_readme_violations "$brand" >/dev/null; then
  fail "README that lists Discord as out of scope must fail"
fi

# --- 3) README that drops the contribute block fails ---
nocontrib="$tmpdir/nocontrib"
mkdir -p "$nocontrib"
write_ok_readme "$nocontrib"
printf '%s\n' "$PITCH" >"$nocontrib/README.md"
if public_readme_violations "$nocontrib" >/dev/null; then
  fail "README that drops the contribute block must fail"
fi

# --- 4) README that promises Windows fails ---
win="$tmpdir/windows"
mkdir -p "$win"
write_ok_readme "$win"
printf '\nWindows and macOS.\n' >>"$win/README.md"
if public_readme_violations "$win" >/dev/null; then
  fail "README that promises Windows must fail"
fi

# --- 5) A README that keeps the face rules passes ---
ok="$tmpdir/ok"
mkdir -p "$ok"
write_ok_readme "$ok"
if ! public_readme_violations "$ok"; then
  fail "a README that keeps pitch, no brand ban, contribute, and no Windows must pass"
fi

# --- 6) The real tree passes ---
if ! public_readme_violations "$ROOT"; then
  fail "the rewritten README must pass the public-face check"
fi

# --- 7) A relative link that points at a missing file fails ---
if ! declare -F public_readme_relative_links >/dev/null; then
  fail "public_readme_relative_links is missing"
fi
broken="$tmpdir/broken-link"
mkdir -p "$broken"
write_ok_readme "$broken"
printf '\n[missing](docs/does-not-exist.md)\n' >>"$broken/README.md"
if public_readme_relative_links "$broken" >/dev/null; then
  fail "a relative link to a missing file must fail"
fi

# --- 8) Relative links that resolve pass, including the real tree ---
if ! public_readme_relative_links "$ok"; then
  fail "resolving relative links on the fixture must pass"
fi
if ! public_readme_relative_links "$ROOT"; then
  fail "relative links in README, CONTRIBUTING, and the code of conduct must resolve"
fi

echo "[test-guardrail-public-readme] OK"
