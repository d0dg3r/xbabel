# 04: Chats, Groups, and Channels lists

**What to build:** The three lists render their rows through the row card of ticket 01, at one fixed height. A **Conversation** without a name falls back to its **Participant** names, and to «Unbenannter Chat» / «Untitled chat» when it has none. The «Search or call a person …» field fills the column. The **Channels** list gets `All | Unread | @Mentioned` like Chats and Groups (counts from the existing unread data; @Mentioned shows 0 when the **Provider** gives no mention data), the time of the latest message on the right instead of the **Account** label, and 34px squircle logos with the **Provider** micro-icon. Groups use Lucide `MessagesSquare` in the rail and in the Groups header.

**Blocked by:** 01, 02

**Status:** done

**Touches:** `crates/xbabel-app/src/ui_calendar/chat_list_column.rs`, `crates/xbabel-app/src/ui_calendar/chats.rs`, `crates/xbabel-app/src/controller/chats/chat_list.rs`, `crates/xbabel-app/src/controller/mod.rs`, `crates/xbabel-app/src/main.rs` (frozen: the rail icon swap must not add lines), `assets/` (Lucide icon)

- [x] **Hub** (row title): a nameless **Conversation** shows its **Participant** names; with none, the localized «Unbenannter Chat» / «Untitled chat».
- [x] **Hub** (Channels filter): `All`, `Unread`, `@Mentioned` with counts, filtering the **Channel** rows of the active **Context**.
- [x] **Hub** (Channel row): the right-hand meta is the latest message time, not the **Account** label.
- [x] **Hub** (rail): the Groups `RailIcon` maps to `MessagesSquare`; **Personen** keep `Users`.
- [x] `crates/xbabel-app/src/ui_calendar/chat_list_column.rs` renders rows through the row card, the full-width search field, the Channels filter pills, and the 34px logos; `crates/xbabel-app/src/main.rs` paints the new Groups icon.
- [x] The allowlist rows of ticket 02 for these lists are removed.
- [x] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.

## Comments

- Done. Hub tests in `crates/xbabel-app/src/controller/chats/tests/conversation_lists.rs`. **Participant** names for a nameless row come from the lines the **Hub** already holds for that **Conversation** (remembered or open stream); no **Provider** or data model change. Ticket 02 seeded no visible-copy allowlist rows for these lists, so none were removed. The Channels triage tab is kept per section like Chats and Groups.
