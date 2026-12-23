# 11: The Conversation title keeps its space

**What to build:** In a small window the title of the open **Conversation** stays readable. Buttons of the header give way first.

**Blocked by:** None (can start immediately)

**Touches:** `crates/xbabel-app/src/surface/conversation.rs`, `crates/xbabel-app/src/ui_calendar/chat_thread.rs`

**Status:** claimed

**Upstream:** `8f7d6a7b`

With list and inspector open at the smallest window (1024 px), the buttons leave roughly 50 to 110 px for the title. This is computed from the code, not seen.

- [ ] `surface` geometry: from the header width and the available actions follows which actions show directly and which move into one overflow menu. The title keeps at least 160 px, or all its text if that is shorter.
- [ ] `surface` geometry: back, call, and video stay direct at every width the window allows. The two **Babelfish** actions move first, then the mail action that opens the **Person** card, then the inspector switch.
- [ ] `surface` geometry: at a wide window every action shows directly, as today.
- [ ] **Hub** UI: `chat_thread.rs` follows that rule, and every moved action works from the menu.
- [ ] Headless test at the seam each checkbox names.

## Comments

- 2026-12-23 (agent, `feat/hub-upstream-ui-ports`): the rule is `conversation_header_layout` in `surface/conversation.rs`; the header moved from `chat_thread.rs` into its own file `ui_calendar/chat_header.rs`, which measures its width and the title and follows the rule. In the smallest window the header is 358 px wide (1024 less rail, list, inspector, the 8 px inset and the 2 px border of the workspace); before, the title had 44 px there.
- With everything moved, 20 px side padding would still leave only 140 px. So the padding drops to 8 px as the last step, and the title gets 164 px.
- The menu closes on an action, on its button, on a click beside it, and when another **Conversation** opens.
- Red before green: `the_title_keeps_160_px_at_every_header_width_the_window_allows`, `babelfish_moves_first_then_mails_then_the_inspector_switch`, `a_short_title_needs_only_its_own_width`, `a_header_that_grows_shows_its_buttons_again` (the width notice was sent while the window draws, where the toolkit drops it). The other view tests were written with the component and were green on their first run.
- Not seen on a screen yet; the look of the menu belongs to the owner check in ticket 15.
- Review: the first version counted with 368 px and missed the 160 px by 4 px in the real window; a menu whose **Conversation** or narrow header went away came back with it. Both fixed, tests red first (`a_menu_that_a_wide_header_took_away_does_not_come_back`).
- `the_open_conversation_hands_every_action_to_the_header` reads the source of `chat_thread.rs`; it proves the wiring is written, not that it runs. The owner check in ticket 15 covers the running window.
