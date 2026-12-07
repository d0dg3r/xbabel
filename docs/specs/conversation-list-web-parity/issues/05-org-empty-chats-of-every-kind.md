# 05: Leere Org-Chats jeder Art verlassen die Liste

**What to build:** Der Org-**Provider** lässt eine Zeile mit `properties.isemptyconversation: "True"` weg, egal ob Direct, Gruppe oder **MeetingChat**. Bisher galt das nur für **MeetingChat**s. Der Webclient zeigt keinen der 9 leeren Gruppen- und 1:1-Chats aus dem Live-Vergleich vom 2026-12-08, auch nicht den vom 2026-11-13 (ADR-0033).

**Blocked by:** None (can start immediately)

**Touches:** `crates/xbabel-teams/src/org_chat/org_message_io.rs`

**Status:** ready-for-agent

- [ ] **Provider** (`list_org_conversations`): Eine leere Gruppe und ein leerer Direct erscheinen nicht; ein Direct mit Nachrichten bleibt.
- [ ] `./scripts/quality-gate.sh` und `./scripts/check-agent-guardrails.sh` grün.

## Comments
