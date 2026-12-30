# 01: Teams Org reports mentions and replies

**Status:** ready-for-agent

**Blocked by:** Today Loop 02

**Touches:** crates/xbabel-core/src/contracts.rs, crates/xbabel-teams/src/org_chat, crates/xbabel-app/src/controller/today.rs, crates/xbabel-app/src/controller/chats

## What to build

The Teams Org **Provider** reads the activity feed with the list refresh and reports the **Conversation**s and **Channel**s with an unread mention of, or reply to, the user. The **Hub** puts these rows on **Today**.

## Acceptance criteria

- [ ] **Provider**: unread `mention`, `mentionInCommunity` and `mentionInChat` with subtype `person` or `tag` name their row; subtypes `channel`, `team` and `everyone` do not
- [ ] **Provider**: unread `reply` and `replyToReply` name their row
- [ ] **Provider**: an activity that is read, also through «mark all as read», names no row
- [ ] **Provider**: a feed that fails or answers `404` names no row, and the list itself still loads
- [ ] **Hub**: `HubController` puts a Group, **MeetingChat** and **Channel** the **Provider** names on **Today** while the row is unread
- [ ] **Hub**: after the row is read it leaves **Today**, although the feed still lists the activity as unread
- [ ] **Hub**: the feed is read in the background; the shell loop does not wait for it

## Notes

- `replyToReply` also appears when somebody answers in a **Channel** post the user only took part in. Check with a recorded feed whether that is a reply to the user. If not, drop it and say so here.
