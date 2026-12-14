#!/usr/bin/env bash
# Zweck: Beweist die Guardrail gegen blockierende Chat-Aufrufe (ADR-0038,
#        network-off-the-chat-mutations Ticket 10) an einem Scratch-Baum: ein direkter
#        Aufruf jeder blockierenden Chat-Methode in einer Controller- oder ui_*-Datei fällt
#        durch; der Wrapper (Allowlist) und Tests gehen durch; der echte Baum ist sauber.
# Aufruf: ./scripts/test-guardrail-chat-blocking-calls.sh
set -euo pipefail

export PATH="/usr/bin:/bin:/usr/local/bin:/usr/sbin:/sbin:${PATH:-}"

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
# shellcheck source=scripts/lib/chat-blocking-calls.sh
source "$ROOT/scripts/lib/chat-blocking-calls.sh"

tmpdir="$(mktemp -d)"
trap 'rm -rf "$tmpdir"' EXIT

fail() { echo "[test-guardrail-chat-blocking-calls] FAIL: $*" >&2; exit 1; }

root="$tmpdir/root"
app="$root/crates/xbabel-app/src"
allow="$tmpdir/chat-blocking-calls.txt"
printf '%s\n' "# path  # reason" \
  "crates/xbabel-app/src/controller/chats/blocking_provider_worker.rs  # the wrapper runs them on its worker" \
  >"$allow"
mkdir -p "$app/controller/chats/tests" "$app/ui_calendar"

methods=(send_text mark_read set_typing edit_message soft_delete_message undo_delete_message
  add_reaction remove_reaction send_gif invoke_card_action send_reply send_mention
  create_scheduled_message cancel_scheduled_message open_stream latest_messages older_messages)

# --- 1) Jede Methode in einer Controller-Datei fällt durch ---
for method in "${methods[@]}"; do
  printf '        let _ = provider.%s(id);\n' "$method" >"$app/controller/chats/open_send.rs"
  hits="$(chat_blocking_call_hits "$root" "$allow")"
  grep -q 'controller/chats/open_send.rs' <<<"$hits" || fail "$method in a controller file not reported"
done
rm "$app/controller/chats/open_send.rs"

# --- 2) ui_*.rs und Dateien unter ui_*/ fallen durch; ein Aufruf über zwei Zeilen auch ---
printf '    provider\n        .mark_read(id);\n' >"$app/ui_calendar/chat_thread.rs"
printf '    let _ = provider.open_stream(id);\n' >"$app/ui_stage.rs"
hits="$(chat_blocking_call_hits "$root" "$allow")"
grep -q 'ui_calendar/chat_thread.rs' <<<"$hits" || fail "call in a ui_*/ file not reported"
grep -q 'ui_stage.rs' <<<"$hits" || fail "call in a ui_*.rs file not reported"
rm "$app/ui_calendar/chat_thread.rs" "$app/ui_stage.rs"

# --- 3) Wrapper (Allowlist), Tests und gleichnamige Fremdmethoden gehen durch ---
printf '        A::MarkRead { conversation_id } => provider.mark_read(&conversation_id),\n' \
  >"$app/controller/chats/blocking_provider_worker.rs"
printf '    let _ = provider.send_text(id, text);\n' >"$app/controller/chats/tests/fake.rs"
printf '    let _ = provider.take_background_latest_messages();\n    hub.send_text_on_account(a, b, c);\n' \
  >"$app/controller/chats/open_history.rs"
hits="$(chat_blocking_call_hits "$root" "$allow")"
[[ -z "$hits" ]] || fail "allowed call reported: $hits"

# --- 4) Allowlist-Eintrag ohne Grund ist ein Treffer ---
printf '%s\n' "crates/xbabel-app/src/controller/chats/other.rs" >>"$allow"
hits="$(chat_blocking_call_hits "$root" "$allow")"
grep -q 'without a one-line reason' <<<"$hits" || fail "allowlist entry without reason not reported"

# --- 5) Echter Baum ---
real="$(chat_blocking_call_hits "$ROOT" "$ROOT/scripts/guard-allowlists/chat-blocking-calls.txt")"
[[ -z "$real" ]] || fail "the real tree calls a blocking chat method directly: $real"

echo "[test-guardrail-chat-blocking-calls] OK"
