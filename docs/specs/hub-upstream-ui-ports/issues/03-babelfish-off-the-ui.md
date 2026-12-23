# 03: Babelfish works without freezing the Hub

**What to build:** Summarise and Translate run in the background. The **Hub** stays usable, shows that **Babelfish** is working, and then shows the **DraftProposal** or the error.

**Blocked by:** None (can start immediately)

**Touches:** `crates/xbabel-app/src/controller/drafts.rs`, `crates/xbabel-app/src/controller/drafts_background.rs` (new), `crates/xbabel-app/src/hub_tick.rs`, `crates/xbabel-app/src/ui_calendar/chat_thread.rs`, `crates/xbabel-app/src/ui_calendar/inspector.rs`, `crates/xbabel-app/src/controller/interface_language/`

**Status:** done

**Upstream:** `64399c6b` (translation part)

- [x] **Hub**: starting a summary or translation of the open **Conversation** returns before the model has answered. The test holds the model's answer back.
- [x] **Hub**: the same for the selected **UnifiedEvent**.
- [x] **Hub**: a poll on the tick stores the **DraftProposal** once and shows it as today.
- [x] **Hub**: the draft belongs to the **Conversation** or event it was started from, also when the user has moved on.
- [x] **Hub**: while one request runs, a second start does nothing and the controls show the busy state.
- [x] **Hub**: a failed or timed-out request shows its sentence and frees the controls.
- [x] **Hub**: the refusal of plain `http` to another machine stays, and the off switch of **Babelfish** still blocks the start.
- [x] **Hub** UI: `chat_thread.rs` and `inspector.rs` call the starting method, and `hub_tick.rs` calls the poll.
- [x] **Hub**: nothing is sent; the result is only ever a **DraftProposal**.
- [x] Headless test at the seam each checkbox names.

## Comments

- Tests need a model they can hold back. Today the test build picks a fixed fake; it becomes injectable.
- The model answers on a worker in the background; the tick stores the answer. Only the worker talks to Ollama, only the **Hub** writes the draft.
- As before, a finished draft opens **Drafts**, now up to a minute after the click and also when the user is elsewhere.
- An answer that comes after **Babelfish** was switched off is dropped.
- The time limit stays 60 seconds and has its own sentence now.
- A draft of a **Context** the filter leaves out does not open **Drafts**: a sentence says where it is. Accept and Discard show only for a draft in the list.
- A removed **Account** gets no draft any more.
- The draft of an event carries its **Account** and **Context**, as before, and no link to the event.
