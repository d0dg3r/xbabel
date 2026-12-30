# 11: Voice messages

**Status:** ready-for-agent

**Blocked by:** 08

**Touches:** vendor/teams-engine/crates/calling, vendor/teams-engine/crates/chatsvc, crates/xbabel-teams, crates/xbabel-app

## What to build

Record, send and play a voice message. A small prototype of the composer control comes first.

## Commits

- `72eec39b` feat(chat): record and send voice messages
- `34ff028f` feat(chat): play voice messages

## Acceptance criteria

- [ ] The engine part is taken or adapted, with its tests
- [ ] **Provider**: a voice message is sent to and read from a **Conversation**
- [ ] `HubController` records, cancels and sends; nothing is sent without a click
- [ ] Record and play controls: `ui_*.rs` and `main.rs` call these methods
