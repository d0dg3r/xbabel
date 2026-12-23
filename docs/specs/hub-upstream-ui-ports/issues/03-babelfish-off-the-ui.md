# 03: Babelfish works without freezing the Hub

**What to build:** Summarise and Translate run in the background. The **Hub** stays usable, shows that **Babelfish** is working, and then shows the **DraftProposal** or the error.

**Blocked by:** None (can start immediately)

**Touches:** `crates/xbabel-app/src/controller/drafts.rs`, `crates/xbabel-app/src/controller/drafts_background.rs` (new), `crates/xbabel-app/src/hub_tick.rs`, `crates/xbabel-app/src/ui_calendar/chat_thread.rs`, `crates/xbabel-app/src/ui_calendar/inspector.rs`, `crates/xbabel-app/src/controller/interface_language/`

**Status:** ready-for-agent

**Upstream:** `64399c6b` (translation part)

- [ ] **Hub**: starting a summary or translation of the open **Conversation** returns before the model has answered. The test holds the model's answer back.
- [ ] **Hub**: the same for the selected **UnifiedEvent**.
- [ ] **Hub**: a poll on the tick stores the **DraftProposal** once and shows it as today.
- [ ] **Hub**: the draft belongs to the **Conversation** or event it was started from, also when the user has moved on.
- [ ] **Hub**: while one request runs, a second start does nothing and the controls show the busy state.
- [ ] **Hub**: a failed or timed-out request shows its sentence and frees the controls.
- [ ] **Hub**: the refusal of plain `http` to another machine stays, and the off switch of **Babelfish** still blocks the start.
- [ ] **Hub** UI: `chat_thread.rs` and `inspector.rs` call the starting method, and `hub_tick.rs` calls the poll.
- [ ] **Hub**: nothing is sent; the result is only ever a **DraftProposal**.
- [ ] Headless test at the seam each checkbox names.

## Comments

- Tests need a model they can hold back. Today the test build picks a fixed fake; it becomes injectable.
