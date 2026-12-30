# 09: Draft line opens the prefilled stream

**What to build:** The compact **DraftProposal** line on **Today** opens the same focused stream with the composer prefilled. Accept stays human. The Drafts browse board stays the second step.

**Blocked by:** 04 Open a Today reply into the focused stream

**Touches:** `crates/xbabel-app/src/controller/today.rs`, `crates/xbabel-app/src/controller/drafts.rs`, `crates/xbabel-app/src/ui_calendar/today.rs`, `crates/xbabel-app/src/ui_calendar/chat_thread.rs`

**Status:** ready-for-agent

- [ ] **Hub**: a **DraftProposal** appears as a compact line on **Today**.
- [ ] **Hub**: opening that draft line opens the same focused stream as a **Today** reply row, with the composer prefilled. The **Today** companion stays beside that stream.
- [ ] **Hub**: Accept stays human. Opening the line does not send.
- [ ] **Hub**: the Drafts browse board still opens from overflow, palette, and shortcut `8`.
- [ ] Shell tests name the Today view and the stream composer.
- [ ] Headless test at the seam each checkbox names.
