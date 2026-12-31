#!/usr/bin/env bash
# Zweck: Beweist die Guardrail gegen Klicks ohne Rolle und Namen (screen-readers) an einem
#        Scratch-Baum: ein nackter Klick fällt durch; `.spoken(…)`, eine `no-role`-Begründung
#        und das Testmodul gehen durch; der echte Baum ist sauber.
# Aufruf: ./scripts/test-guardrail-nameless-clicks.sh
set -euo pipefail

export PATH="/usr/bin:/bin:/usr/local/bin:/usr/sbin:/sbin:${PATH:-}"

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
# shellcheck source=scripts/lib/nameless-clicks.sh
source "$ROOT/scripts/lib/nameless-clicks.sh"

tmpdir="$(mktemp -d)"
trap 'rm -rf "$tmpdir"' EXIT
fail() { echo "[test-guardrail-nameless-clicks] FAIL: $*" >&2; exit 1; }
app="$tmpdir/crates/xbabel-app/src"
mkdir -p "$app/ui_calendar"

draw() { printf '%s\n' "$@" >"$app/ui_calendar/row.rs"; nameless_clicks "$tmpdir"; }

[[ "$(draw '    div()' '        .id("a")' '        .on_click(open)')" == *row.rs:3 ]] \
  || fail "a bare click is not reported"
[[ -z "$(draw '    div()' '        .spoken("a", Role::Button, name)' '        .on_click(open)')" ]] \
  || fail "a named control is reported"
[[ -z "$(draw '    div()' '        // no-role: the row has it.' '        .on_click(open)')" ]] \
  || fail "a reasoned exception is reported"
[[ -z "$(draw '#[cfg(test)]' 'mod tests {' '    div()' '        .on_click(open)')" ]] \
  || fail "the test module is reported"
[[ -z "$(nameless_clicks "$ROOT")" ]] || fail "the real tree has nameless clicks"
echo "[test-guardrail-nameless-clicks] OK"
