# 02: Personal lässt versteckte und leere Chats weg

**What to build:** Die Personal-Liste aus dem CSA-Snapshot lässt eine Zeile mit `hidden: true` und eine Zeile mit `isEmptyConversation: true` weg, so wie die Org-Liste leere Besprechungen schon weglässt (ADR-0033).

**Blocked by:** None (can start immediately)

**Touches:** `crates/xbabel-teams/src/personal_chat.rs`

**Status:** ready-for-agent

- [ ] **Provider** (Personal-Liste, `list_personal_conversations`): Eine CSA-Zeile mit `hidden: true` erscheint nicht.
- [ ] **Provider** (Personal-Liste, `list_personal_conversations`): Eine CSA-**MeetingChat** mit `isEmptyConversation: true` erscheint nicht; eine **MeetingChat** mit Nachrichten bleibt.
- [ ] `./scripts/quality-gate.sh` und `./scripts/check-agent-guardrails.sh` grün.

## Comments
