# 04: Chats ohne Aktivität seit 183 Tagen verlassen die Liste

**What to build:** Chats und Gruppen listen eine **Conversation** nur, wenn ihre letzte Nachricht laut **Provider** höchstens 183 Tage alt ist. Angeheftete **Conversation**s und solche ohne bekannte Zeit bleiben (ADR-0033).

**Blocked by:** None (can start immediately)

**Touches:** `crates/xbabel-app/src/controller/chats/chat_list.rs`

**Status:** ready-for-agent

- [ ] **Hub** (`HubController::chat_list_rows`): Eine Direct-**Conversation** mit letzter Nachricht vor 184 Tagen fehlt; eine vor 182 Tagen bleibt.
- [ ] **Hub** (`HubController::group_list_rows`): Dieselbe Regel gilt für Gruppen und **MeetingChat**s.
- [ ] **Hub** (`HubController::chat_list_rows`): Eine angeheftete **Conversation** vor 184 Tagen bleibt.
- [ ] **Hub** (`HubController::chat_list_rows`): Eine **Conversation** ohne bekannte Zeit bleibt.
- [ ] `./scripts/quality-gate.sh` und `./scripts/check-agent-guardrails.sh` grün.

## Comments
