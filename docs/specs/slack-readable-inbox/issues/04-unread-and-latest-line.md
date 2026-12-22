# 04: Unread and latest line in the background

**What to build:** The first Slack list shows memberships and titles. Unread counts and the latest line fill in the background, at most once a minute per Slack **Account**, newest `updated` first. After enrichment, a **Conversation** with no chat line and unread zero leaves the list. The 183-day window uses Slack `updated`. Cache keeps the last preview. Matrix does not gain this Slack enrichment path.

**Blocked by:** 03 Membership list with Participant names

**Touches:** `crates/xbabel-slack/src/lib.rs`, `crates/xbabel-app/src/controller/chats/chat_list.rs`, `crates/xbabel-app/src/controller/chats/open_conversation.rs`

**Status:** ready-for-agent

- [ ] Slack **Provider**: Direct unread and latest line come from mock `conversations.info` (`unread_count_display`, `latest`). Group unread counts history newer than `last_read`, skips the signed-in user, stops at 99; all-zero `last_read` counts up to 99. The test names `xbabel-slack`.
- [ ] Slack **Provider**: latest line is the last real chat text; a file without text is «Datei» / «File» for the active language input the **Provider** is given, or the stable placeholder the **Hub** localises; join and leave subtypes are skipped. The test names `xbabel-slack`.
- [ ] Slack **Provider**: enrichment runs at most once a minute per **Account**, newest `updated` first; a leftover **Conversation** keeps its previous preview until a later minute. The test names `xbabel-slack`.
- [ ] **Hub**: first refresh can show Slack rows with titles before unread and latest line arrive.
- [ ] **Hub**: after enrichment, a Slack **Conversation** with no chat line and unread zero is gone from the list and from the SQLite cache. A Slack **Conversation** with a chat line stays.
- [ ] **Hub**: a Slack **Conversation** whose `updated` is older than 183 days before the newest **Hub** activity is hidden; a Slack **Conversation** with no timestamp stays. The test reads activity from the Slack **Provider**.
- [ ] **Hub**: Matrix list refresh still does not start Slack-style per-**Conversation** enrichment.
- [ ] Headless test at the seam each checkbox names.
