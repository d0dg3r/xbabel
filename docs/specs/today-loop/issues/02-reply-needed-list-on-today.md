# 02: Reply-needed list on Today

**What to build:** **Today** shows one scrollable list of rows that need a reply. Every unread Direct **Conversation** is on it. A Group, **MeetingChat**, or **Channel** is on it only when its **Provider** mention or reply-to-the-user flag is true and unread remains. Missing flags keep that row off **Today**. An `@word` in the latest line does not count. The list follows last activity, has no cap of five, and follows the active **Context**.

**Blocked by:** None (can start immediately)

**Touches:** `crates/xbabel-core/src/domain.rs`, `crates/xbabel-app/src/controller/today.rs`, `crates/xbabel-app/src/controller/stream.rs`, `crates/xbabel-app/src/controller/chats/chat_list.rs`, `crates/xbabel-app/src/ui_calendar/today.rs`

**Status:** ready-for-agent

Prototype state the **Hub** model must express (`spikes/today-loop`):

```
replyNeeded(row):
  Direct -> unread
  Group | MeetingChat | Channel -> unread AND providerMentionOrReply
```

- [ ] **Hub**: every Direct **Conversation** with `unread_count > 0` in the active **Context** is on the **Today** reply-needed list.
- [ ] **Hub**: a Group, **MeetingChat**, or **Channel** with unread and no **Provider** mention or reply flag stays off **Today**. The same row still counts on its browse list.
- [ ] **Hub**: a Group, **MeetingChat**, or **Channel** with unread and a fixture flag true appears on the list. Flags default false. This ticket adds no **Provider** fetch.
- [ ] **Hub**: an `@word` in the latest line of a Group, **MeetingChat**, or **Channel** does not put that row on **Today**.
- [ ] **Hub**: the list is one list, ordered by last activity, newest first. A row without a timestamp sorts after those with one, then by title.
- [ ] **Hub**: a sixth reply-needed row stays on the list. There is no cap of five and no «Alle Chats» jump to Chats.
- [ ] **Hub**: Work hides Personal rows; Personal hides Work rows; All shows both.
- [ ] **Hub**: each row exposes title, Direct / Group / **MeetingChat** / **Channel** mark, **Account**, **Context**, and latest line.
- [ ] **Hub**: with nothing that needs a reply, the list stays and says nothing needs a reply.
- [ ] **Hub**: the **Today** view paints that list. A shell test names the Today view.
- [ ] Headless test at the seam each checkbox names. Fixture flags live on the **Hub**; no live **Provider** mention fetch.
