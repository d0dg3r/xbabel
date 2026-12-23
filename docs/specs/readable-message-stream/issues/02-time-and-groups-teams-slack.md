# 02: Time and five-minute groups for Teams and Slack

**What to build:** Teams and Slack messages show their local time beside the sender. A grouped message shows it on hover. A pause of more than five minutes starts a new group.

**Blocked by:** PR #87 ([network-off-the-chat-mutations](https://github.com/d0dg3r/xbabel/pull/87)) merged into `main`

**Touches:** `crates/xbabel-core/src/domain.rs`, `crates/xbabel-teams/src/org_chat/org_message.rs`, `crates/xbabel-slack/src/lib.rs`, `crates/xbabel-app/src/controller/stream.rs`, `crates/xbabel-app/src/ui_calendar/chat_thread.rs`, `crates/xbabel-app/src/main.rs`

**Status:** ready-for-agent

- [ ] Teams **Provider** (`xbabel-teams`): Org and Personal lines carry the sent time Teams stores.
- [ ] Slack **Provider** (`xbabel-slack`): lines carry the time from `ts`.
- [ ] **Hub**: the first message of a group shows its time beside the sender, in the local zone. The test reads the time a **Provider** fixture stores.
- [ ] **Hub**: a message more than five minutes after the previous one starts a new group; exactly five minutes does not. A change of sender still starts one.
- [ ] **Hub**: a line without a time shows none and groups by sender as today. Matrix, Talk, and plugin lines are in this state after this ticket.
- [ ] **Hub** UI: the stream file paints the time on the first message and reveals it on hover for a grouped one.
- [ ] **Hub**: the controller reads no wall clock for this; the shell passes time and zone in.
- [ ] Headless test at the seam each checkbox names.
