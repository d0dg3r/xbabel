# 01: Show and set reactions

**What to build:** A Slack message shows its reactions with counts. Selecting a message offers 👍 ❤️ 😂.

**Blocked by:** PR #87 ([network-off-the-chat-mutations](https://github.com/d0dg3r/xbabel/pull/87)) merged into `main`

**Touches:** `crates/xbabel-core/src/contracts.rs`, `crates/xbabel-slack/src/lib.rs`, `crates/xbabel-teams/src/org_chat/mod.rs`, `crates/xbabel-teams/src/personal_chat.rs`, `crates/xbabel-app/src/controller/chats/message_actions.rs`, `crates/xbabel-app/src/controller/connect_copy.rs`, `crates/xbabel-app/src/ui_calendar/chat_thread.rs`

**Status:** done

- [x] Slack **Provider** (`xbabel-slack`): history maps reactions with Slack's count, also when the user list is shorter. A skin tone maps to the base emoji.
- [x] Slack **Provider**: like, heart, and laugh send `reactions.add` with `+1`, `heart`, and `joy`. `already_reacted` is a success.
- [x] Slack **Provider**: the sign-in URL asks for `reactions:write` beside today's scopes.
- [x] **Hub**: selecting a Slack message offers exactly the three reactions; Reply, Edit, and Delete are absent after this ticket.
- [x] **Hub**: Teams Org and Personal messages offer the same actions as today. Matrix, Talk, and plugin messages offer none.
- [x] **Hub**: «Ältere Nachrichten laden» stays on Teams and is absent on Slack.
- [x] **Hub**: a set reaction appears after the background refresh; the click does not wait for Slack.
- [x] **Hub**: `missing_scope` shows the Slack sentence, keeps the stream, and sending still works.
- [x] **Hub**: the Slack hint in **Settings** names `reactions:write` in both languages.
- [x] **Hub** UI: the stream file shows a known emoji as its glyph and a custom one as `:name:`.
- [x] Headless test at the seam each checkbox names.
