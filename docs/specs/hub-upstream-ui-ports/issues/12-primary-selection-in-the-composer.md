# 12: Select to copy and middle-click paste in the composer

**What to build:** On Linux, text selected in the composer lands on the primary selection, and a middle-click pastes the primary selection into it.

**Blocked by:** None (can start immediately)

**Touches:** `crates/xbabel-app/src/ui_calendar/composer_primary_selection.rs` (new), `crates/xbabel-app/src/ui_calendar/chat_thread.rs`, `crates/xbabel-app/src/ui_call_cockpit/widgets.rs`

**Status:** done

**Upstream:** `de579985`

- [x] **Hub** UI: selecting text in the composer with the mouse writes it to the primary selection. The normal clipboard stays unchanged (view test).
- [x] **Hub** UI: a click without a selection leaves the primary selection unchanged.
- [x] **Hub** UI: a middle-click pastes the primary selection at the cursor and sends nothing, also when the text has line breaks.
- [x] **Hub** UI: a middle-click with an empty primary selection changes nothing.
- [x] **Hub** UI: both composers do this, in Chats and in the **Call** chat.
- [x] No patched toolkit crate.
- [x] Headless test at the seam each checkbox names.

## Comments

- Upstream pastes at the pointer. That needs a change in the toolkit; at the cursor is accepted here.
