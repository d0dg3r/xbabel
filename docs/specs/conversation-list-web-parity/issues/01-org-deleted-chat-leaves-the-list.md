# 01: Ein in Teams gelöschter Org-Chat verlässt die Liste

**What to build:** «Chat löschen» in Teams setzt `properties.clearHistoryTime` auf die Zeit der letzten Nachricht. Der Org-**Provider** liest diese Zeit wie `unpinnedTime` / `historyHiddenTime` als Ausblendezeit: Die **Conversation** gilt als ausgeblendet, solange ihre letzte Nachricht nicht neuer ist. Kommt eine neue Nachricht, ist sie wieder da (ADR-0033).

**Blocked by:** None (can start immediately)

**Touches:** `crates/xbabel-teams/src/org_chat/org_message_io.rs`

**Status:** ready-for-agent

- [ ] **Provider** (`TeamsOrgLibraryChat`): Eine Zeile mit `clearHistoryTime` gleich der letzten Nachricht meldet `conversation_hidden == true`.
- [ ] **Provider** (`TeamsOrgLibraryChat`): Eine Zeile mit einer Nachricht nach `clearHistoryTime` meldet `conversation_hidden == false`.
- [ ] `./scripts/quality-gate.sh` und `./scripts/check-agent-guardrails.sh` grün.

## Comments
