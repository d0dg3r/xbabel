# 03: Membership list with Participant names

**What to build:** After a valid Slack **Session**, the **Hub** lists **Conversation**s the person already belongs to, with **Participant** names. IMs appear on **Chats**. MPIMs and private Slack channels appear on **Gruppen**. Public Slack channels stay absent. The list is fetched in the background so the one-second tick does not wait on Slack.

**Blocked by:** 01 Classic user token Session in Settings

**Touches:** `crates/xbabel-slack/src/lib.rs`, `crates/xbabel-app/src/controller/chats/open_conversation.rs`, `crates/xbabel-app/src/controller/chats/chat_list.rs`

**Status:** ready-for-agent

- [ ] Slack **Provider**: mock HTTP lists via `users.conversations` with `im,mpim,private_channel`, follows `next_cursor` until Slack returns no further page, and pages `users.list` the same way. The test names `xbabel-slack`.
- [ ] Slack **Provider**: IM maps to Direct with the other **Participant** display name (user id if the name is missing); MPIM maps to Group with the other **Participant** names, without the signed-in user; private channel maps to Group with the channel name; a public channel is dropped. The test names `xbabel-slack`.
- [ ] Slack **Provider**: `begin_background_inbox_refresh` starts list work off the caller; `take_background_inbox_refresh` returns the finished memberships. The test names `xbabel-slack`.
- [ ] **Hub**: after refresh, a Slack Direct is on `chat_list_rows` (**Chats**) and a Slack Group is on `group_list_rows` (**Gruppen**). A public Slack channel is on neither. **Channels** stays empty for that Slack **Account**.
- [ ] **Hub**: **Context** Work hides a Personal Slack **Conversation**; **Context** All shows it.
- [ ] **Hub**: `area_rail` still returns Today, Calendar, Chats, Groups, Channels, Personen, Calls, Drafts, Settings, in that order.
- [ ] **Hub**: a Slack list error keeps the cached Slack rows and does not wipe Teams rows.
- [ ] Headless test at the seam each checkbox names.
