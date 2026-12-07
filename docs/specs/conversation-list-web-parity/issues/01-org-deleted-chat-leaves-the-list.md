# 01: Ein in Teams gelöschter Org-Chat verlässt die Liste

**What to build:** «Chat löschen» in Teams setzt `properties.clearHistoryTime` auf die Zeit der letzten Nachricht. Der Org-**Provider** liest diese Zeit wie `unpinnedTime` / `historyHiddenTime` als Ausblendezeit: Die **Conversation** gilt als ausgeblendet, solange ihre letzte Nachricht nicht neuer ist. Kommt eine neue Nachricht, ist sie wieder da (ADR-0033).

**Blocked by:** None (can start immediately)

**Touches:** `crates/xbabel-teams/src/org_chat/org_message_io.rs`

**Status:** done

- [x] **Provider** (`TeamsOrgLibraryChat`): Eine Zeile mit `clearHistoryTime` gleich der letzten Nachricht meldet `conversation_hidden == true`.
- [x] **Provider** (`TeamsOrgLibraryChat`): Eine Zeile mit einer Nachricht nach `clearHistoryTime` meldet `conversation_hidden == false`.
- [x] `./scripts/quality-gate.sh` und `./scripts/check-agent-guardrails.sh` grün.

## Comments

- 2026-12-07: Provider-Tests in `crates/xbabel-teams/tests/org_conversation_list.rs`: `org_listing_hides_a_chat_deleted_in_teams` (Checkbox 1, RED→GREEN), `org_listing_shows_a_deleted_chat_again_after_a_new_message` (Checkbox 2; sofort grün, weil die Regel «bis eine neuere Nachricht kommt» schon für `unpinnedTime` galt. Eine Mutation `last <= hidden_at` → `true` macht ihn rot). Fixture-Zeit aus dem Live-Fall: `clearHistoryTime` = `originalarrivaltime` auf die Millisekunde.
