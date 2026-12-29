#!/usr/bin/env bash
# Zweck: Tages-Wrapper schreibt Inventar und Briefing, Ledger bleibt unverändert.
# Aufruf: ./scripts/test-upstream-daily-sync.sh
set -euo pipefail

export PATH="/usr/bin:/bin:/usr/local/bin:/usr/sbin:/sbin:${PATH:-}"

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
DAILY="$ROOT/scripts/upstream-daily-sync.sh"

fail() {
  echo "[test-upstream-daily-sync] FAIL: $*" >&2
  exit 1
}

make_repo() {
  local dir="$1"
  mkdir -p "$dir"
  git -C "$dir" init -q -b main
  git -C "$dir" config user.email "sync@example.com"
  git -C "$dir" config user.name "Sync Fixture"
}

commit_file() {
  local dir="$1" path="$2" subject="$3"
  mkdir -p "$dir/$(dirname "$path")"
  printf '%s\n' "$subject" >"$dir/$path"
  git -C "$dir" add "$path"
  git -C "$dir" commit -q -m "$subject"
}

tmpdir="$(mktemp -d)"
trap 'rm -rf "$tmpdir"' EXIT

repo="$tmpdir/upstream"
make_repo "$repo"
commit_file "$repo" "README.md" "base"
cursor="$(git -C "$repo" rev-parse HEAD)"
commit_file "$repo" "crates/calling/src/lib.rs" "fix(calls): recover after ICE failure"
wanted="$(git -C "$repo" rev-parse HEAD)"

ledger="$tmpdir/UPSTREAM_LEDGER.md"
printf '%s\n' '# ledger fixture' 'keep-me' >"$ledger"
ledger_before="$(cksum "$ledger")"
state="$tmpdir/state"
cursor_file="$tmpdir/UPSTREAM_CURSOR"
printf '%s\n' "$cursor" >"$cursor_file"

if [[ ! -x "$DAILY" ]]; then
  fail "daily wrapper is missing: $DAILY"
fi

# --- ticket 05: one invocation writes inventory and briefing ---
"$DAILY" --repo "$repo" --cursor-file "$cursor_file" --ledger "$ledger" --state-dir "$state"
[[ -f "$state/inventory.tsv" ]] || fail "inventory.tsv missing"
[[ -f "$state/briefing.md" ]] || fail "briefing.md missing"
grep -q "$wanted" "$state/inventory.tsv" || fail "inventory missing SHA $wanted"
grep -q "$wanted" "$state/briefing.md" || fail "briefing missing SHA $wanted"

# --- ticket 05: ledger bytes stay the same ---
ledger_after="$(cksum "$ledger")"
[[ "$ledger_before" == "$ledger_after" ]] || fail "daily wrapper changed the ledger"

# --- ticket 05: timer is daily Europe/Zurich; service starts the wrapper only ---
timer="$ROOT/scripts/systemd/xbabel-upstream-sync.timer"
service="$ROOT/scripts/systemd/xbabel-upstream-sync.service"
[[ -f "$timer" ]] || fail "timer unit missing: $timer"
[[ -f "$service" ]] || fail "service unit missing: $service"
grep -q 'OnCalendar=' "$timer" || fail "timer has no OnCalendar"
# systemd kennt kein `Timezone=` im Abschnitt [Timer]; die Zone gehört in OnCalendar.
grep -Eq '^OnCalendar=.* Europe/Zurich$' "$timer" || fail "OnCalendar does not name Europe/Zurich"
grep -q '^Timezone=' "$timer" && fail "timer uses Timezone=, which systemd ignores"
grep -q 'upstream-daily-sync.sh' "$service" || fail "service does not start the daily wrapper"
if grep -E -q 'cherry-pick|gh pr create|git push' "$service"; then
  fail "service unit names a take or pull-request command"
fi

# --- setup note ---
setup="$ROOT/docs/setup/upstream-daily-sync.md"
[[ -f "$setup" ]] || fail "setup note missing: $setup"
grep -q 'systemctl --user' "$setup" || fail "setup note does not name systemctl --user"
grep -q 'briefing only' "$setup" || fail "setup note does not say the timer writes a briefing only"

# --- a fetch failure leaves the previous briefing ---
printf '%s\n' 'previous briefing stays' >"$state/briefing.md"
set +e
"$DAILY" --url "$tmpdir/missing.git" --cache "$tmpdir/bad-cache" --cursor-file "$cursor_file" --ledger "$ledger" --state-dir "$state" >/dev/null 2>"$tmpdir/daily.err"
daily_status=$?
set -e
[[ "$daily_status" -ne 0 ]] || fail "daily wrapper succeeded on a missing upstream URL"
grep -q 'previous briefing stays' "$state/briefing.md" || fail "failed run replaced the previous briefing"

echo "[test-upstream-daily-sync] OK"
