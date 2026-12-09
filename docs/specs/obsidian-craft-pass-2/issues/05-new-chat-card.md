# 05: New-chat card

**What to build:** «+» in the Chats header opens one card above the list rows: a single «An: Person, Name oder E-Mail» / «To: person, name, or email» field driving the existing directory search, with its hits below. The list rows stay visible under the card. The card closes with an `X` icon button, or with Escape while its field is focused. The second search field and the worded «Cancel» disappear.

**Blocked by:** 04

**Status:** ready-for-agent

**Touches:** `crates/xbabel-app/src/ui_calendar/chat_list_column.rs`, `crates/xbabel-app/src/ui_calendar/chats.rs`, the chats controller

- [ ] **Hub** (new-chat state): opening the card keeps the visible **Conversation** rows unchanged; closing it clears the query.
- [ ] **Hub** (field): one localized placeholder; its hits are the existing directory search hits.
- [ ] **Hub** (Escape): Escape with the field focused closes the card.
- [ ] `crates/xbabel-app/src/ui_calendar/chat_list_column.rs` renders the card with one field and the `X` icon button above the rows.
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.
