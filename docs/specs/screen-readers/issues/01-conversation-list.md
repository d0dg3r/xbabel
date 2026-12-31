# 01: The Conversation list is read and pressed

**What to build:** A screen reader reads each row of the **Conversation** list and can open it. This ticket also builds the helper, the test seam and the guardrail the others use. See [spec](../spec.md).

**Blocked by:** None (can start immediately)

**Touches:** `crates/xbabel-app/src/ui_calendar/row_card.rs`, `crates/xbabel-app/src/ui_calendar/chat_list_column.rs`, `crates/xbabel-app/src/ui_calendar/icon_button.rs`, a new controller file for the sentences, `scripts/check-agent-guardrails.sh`

**Status:** ready-for-agent

- [ ] **Hub** seam: a row's sentence has name, unread count, presence and latest line, in both languages.
- [ ] `ui_*.rs` seam: the drawn list is a list with a name; each row is a list item with its sentence, position and count; the open row is selected.
- [ ] `ui_*.rs` seam: pressing a row through its role opens the **Conversation**.
- [ ] `ui_*.rs` seam: filters, archive and the other icons of the column have the name of their tooltip.
- [ ] A click on an element without a role in a `ui_*` file fails the guardrails unless the allowlist has it; the allowlist only shrinks.
