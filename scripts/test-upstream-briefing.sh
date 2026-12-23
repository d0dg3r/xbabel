#!/usr/bin/env bash
# Zweck: Briefing aus einem Inventar, XDG-State, Ledger bleibt unverändert.
# Aufruf: ./scripts/test-upstream-briefing.sh
set -euo pipefail

export PATH="/usr/bin:/bin:/usr/local/bin:/usr/sbin:/sbin:${PATH:-}"

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
BRIEFING="$ROOT/scripts/upstream-briefing.sh"

fail() {
  echo "[test-upstream-briefing] FAIL: $*" >&2
  exit 1
}

tmpdir="$(mktemp -d)"
trap 'rm -rf "$tmpdir"' EXIT

inventory="$tmpdir/inventory.tsv"
ledger="$tmpdir/UPSTREAM_LEDGER.md"
state="$tmpdir/state"
printf '%s\n' \
  $'aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\tfix(calls): recover after ICE failure\tvendored\topen\tcrates/calling/src/lib.rs' \
  >"$inventory"
printf '%s\n' '# ledger fixture' 'do-not-touch' >"$ledger"
ledger_before="$(cksum "$ledger")"

if [[ ! -x "$BRIEFING" ]]; then
  fail "briefing command is missing: $BRIEFING"
fi

# --- ticket 03: briefing file lands under the XDG state directory ---
"$BRIEFING" --inventory "$inventory" --ledger "$ledger" --state-dir "$state"
briefing_file="$state/briefing.md"
[[ -f "$briefing_file" ]] || fail "briefing file missing: $briefing_file"

# --- ticket 03: ledger bytes stay the same ---
ledger_after="$(cksum "$ledger")"
[[ "$ledger_before" == "$ledger_after" ]] || fail "ledger changed during briefing"

# --- ticket 03: security, then other vendored, then shell ---
order_inv="$tmpdir/order.tsv"
printf '%s\n' \
  $'bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb\tfeat(theme): follow the desktop theme\tshell\topen\tcrates/app/src/main.rs' \
  $'cccccccccccccccccccccccccccccccccccccccc\tfix(calls): recover after ICE failure\tvendored\topen\tcrates/calling/src/lib.rs' \
  $'dddddddddddddddddddddddddddddddddddddddd\tfix(security): refuse a card that asks for a token\tvendored\topen\tcrates/session/src/lib.rs' \
  >"$order_inv"
order_state="$tmpdir/order-state"
"$BRIEFING" --inventory "$order_inv" --ledger "$ledger" --state-dir "$order_state"
order_text="$(cat "$order_state/briefing.md")"
sec_at="$(grep -n 'dddddddddddddddddddddddddddddddddddddddd' <<<"$order_text" | head -n 1 | cut -d: -f1)"
call_at="$(grep -n 'cccccccccccccccccccccccccccccccccccccccc' <<<"$order_text" | head -n 1 | cut -d: -f1)"
shell_at="$(grep -n 'bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb' <<<"$order_text" | head -n 1 | cut -d: -f1)"
[[ -n "$sec_at" && -n "$call_at" && -n "$shell_at" ]] || fail "briefing missing one of the three SHAs: $order_text"
if (( sec_at >= call_at || call_at >= shell_at )); then
  fail "briefing order is not security, vendored, shell: $order_text"
fi

# --- ticket 03: a second run keeps the same SHA order ---
first_order="$(grep -oE '[0-9a-f]{40}' "$order_state/briefing.md" | paste -sd ' ' -)"
"$BRIEFING" --inventory "$order_inv" --ledger "$ledger" --state-dir "$order_state"
second_order="$(grep -oE '[0-9a-f]{40}' "$order_state/briefing.md" | paste -sd ' ' -)"
[[ "$first_order" == "$second_order" ]] || fail "second briefing SHA order changed: $first_order vs $second_order"

# --- default state dir is XDG_STATE_HOME/xbabel/upstream-sync ---
xdg_state="$tmpdir/xdg-state"
XDG_STATE_HOME="$xdg_state" "$BRIEFING" --inventory "$inventory" --ledger "$ledger"
[[ -f "$xdg_state/xbabel/upstream-sync/briefing.md" ]] || fail "default XDG briefing missing"

# --- ticket 08: browser sorts after vendored and before shell ---
browser_inv="$tmpdir/browser-order.tsv"
printf '%s\n' \
  $'bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb\tfeat(theme): follow the desktop theme\tshell\topen\tcrates/app/src/main.rs' \
  $'eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee\tfix(sign-in): reopen the browser after quit\tbrowser\topen\tcrates/browser/src/lib.rs' \
  $'cccccccccccccccccccccccccccccccccccccccc\tfix(calls): recover after ICE failure\tvendored\topen\tcrates/calling/src/lib.rs' \
  >"$browser_inv"
browser_state="$tmpdir/browser-state"
"$BRIEFING" --inventory "$browser_inv" --ledger "$ledger" --state-dir "$browser_state"
browser_text="$(cat "$browser_state/briefing.md")"
vend_at="$(grep -n 'cccccccccccccccccccccccccccccccccccccccc' <<<"$browser_text" | head -n 1 | cut -d: -f1)"
browser_at="$(grep -n 'eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee' <<<"$browser_text" | head -n 1 | cut -d: -f1)"
shell_at="$(grep -n 'bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb' <<<"$browser_text" | head -n 1 | cut -d: -f1)"
[[ -n "$vend_at" && -n "$browser_at" && -n "$shell_at" ]] || fail "briefing missing vendored, browser, or shell SHA: $browser_text"
if (( vend_at >= browser_at || browser_at >= shell_at )); then
  fail "briefing order is not vendored, browser, shell: $browser_text"
fi

# --- ticket 08: call-ui sorts after browser and before chat-ui ---
call_inv="$tmpdir/call-order.tsv"
printf '%s\n' \
  $'ffffffffffffffffffffffffffffffffffffffff\tfix(chat): stay unread while away\tchat-ui\topen\tcrates/app-conversation/src/lib.rs' \
  $'9999999999999999999999999999999999999999\tfix(calls): gallery tiles keep the raised hand\tcall-ui\topen\tcrates/app-call/src/lib.rs' \
  $'eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee\tfix(sign-in): reopen the browser after quit\tbrowser\topen\tcrates/browser/src/lib.rs' \
  >"$call_inv"
call_state="$tmpdir/call-state"
"$BRIEFING" --inventory "$call_inv" --ledger "$ledger" --state-dir "$call_state"
call_text="$(cat "$call_state/briefing.md")"
browser_at="$(grep -n 'eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee' <<<"$call_text" | head -n 1 | cut -d: -f1)"
call_at="$(grep -n '9999999999999999999999999999999999999999' <<<"$call_text" | head -n 1 | cut -d: -f1)"
chat_at="$(grep -n 'ffffffffffffffffffffffffffffffffffffffff' <<<"$call_text" | head -n 1 | cut -d: -f1)"
[[ -n "$browser_at" && -n "$call_at" && -n "$chat_at" ]] || fail "briefing missing browser, call-ui, or chat-ui SHA: $call_text"
if (( browser_at >= call_at || call_at >= chat_at )); then
  fail "briefing order is not browser, call-ui, chat-ui: $call_text"
fi

# --- ticket 08: chat-ui sorts after call-ui and before shell ---
chat_inv="$tmpdir/chat-order.tsv"
printf '%s\n' \
  $'bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb\tfeat(theme): follow the desktop theme\tshell\topen\tcrates/app/src/main.rs' \
  $'ffffffffffffffffffffffffffffffffffffffff\tfix(chat): stay unread while away\tchat-ui\topen\tcrates/app-conversation/src/lib.rs' \
  $'9999999999999999999999999999999999999999\tfix(calls): gallery tiles keep the raised hand\tcall-ui\topen\tcrates/app-call/src/lib.rs' \
  >"$chat_inv"
chat_state="$tmpdir/chat-state"
"$BRIEFING" --inventory "$chat_inv" --ledger "$ledger" --state-dir "$chat_state"
chat_text="$(cat "$chat_state/briefing.md")"
call_at="$(grep -n '9999999999999999999999999999999999999999' <<<"$chat_text" | head -n 1 | cut -d: -f1)"
chat_at="$(grep -n 'ffffffffffffffffffffffffffffffffffffffff' <<<"$chat_text" | head -n 1 | cut -d: -f1)"
shell_at="$(grep -n 'bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb' <<<"$chat_text" | head -n 1 | cut -d: -f1)"
[[ -n "$call_at" && -n "$chat_at" && -n "$shell_at" ]] || fail "briefing missing call-ui, chat-ui, or shell SHA: $chat_text"
if (( call_at >= chat_at || chat_at >= shell_at )); then
  fail "briefing order is not call-ui, chat-ui, shell: $chat_text"
fi

echo "[test-upstream-briefing] OK"
