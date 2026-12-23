#!/usr/bin/env bash
# Zweck: Nach einem Ja trägt der Ledger neue SHAs als pending ein.
# Aufruf: ./scripts/test-upstream-ledger-pending.sh
set -euo pipefail

export PATH="/usr/bin:/bin:/usr/local/bin:/usr/sbin:/sbin:${PATH:-}"

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
PENDING="$ROOT/scripts/upstream-ledger-pending.sh"

fail() {
  echo "[test-upstream-ledger-pending] FAIL: $*" >&2
  exit 1
}

tmpdir="$(mktemp -d)"
trap 'rm -rf "$tmpdir"' EXIT

ledger="$tmpdir/UPSTREAM_LEDGER.md"
cat >"$ledger" <<'EOF'
| SHA | Subject | Ticket | State | Note |
|-----|---------|--------|-------|------|
| `aaaaaaaa` | already taken | 01 | taken | Applied clean. |
EOF

if [[ ! -x "$PENDING" ]]; then
  fail "ledger pending command is missing: $PENDING"
fi

# --- a new SHA is appended as pending ---
"$PENDING" --ledger "$ledger" --sha bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb --subject "fix(calls): recover after ICE failure"
grep -q '| `bbbbbbbb` | fix(calls): recover after ICE failure |' "$ledger" || fail "pending row missing: $(cat "$ledger")"
grep -q '| pending |' "$ledger" || fail "pending state missing: $(cat "$ledger")"

# --- an already decided SHA stays taken ---
"$PENDING" --ledger "$ledger" --sha aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa --subject "already taken"
taken_rows="$(grep -c '| `aaaaaaaa` |' "$ledger" || true)"
[[ "$taken_rows" -eq 1 ]] || fail "decided SHA was duplicated: $(cat "$ledger")"
grep -q '| `aaaaaaaa` | already taken | 01 | taken |' "$ledger" || fail "decided row was rewritten: $(cat "$ledger")"

echo "[test-upstream-ledger-pending] OK"
