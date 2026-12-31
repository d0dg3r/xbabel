# 01: Teams Org reports mentions and replies

**Status:** done

**Blocked by:** Today Loop 02

**Touches:** crates/xbabel-core/src/contracts.rs, crates/xbabel-teams/src/org_chat, crates/xbabel-app/src/controller/today.rs, crates/xbabel-app/src/controller/chats

## What to build

The Teams Org **Provider** reads the activity feed with the list refresh and reports the **Conversation**s and **Channel**s with an unread mention of, or reply to, the user. The **Hub** puts these rows on **Today**.

## Acceptance criteria

- [x] **Provider**: unread `mention`, `mentionInCommunity` and `mentionInChat` with subtype `person` or `tag` name their row; subtypes `channel`, `team` and `everyone` do not
- [x] **Provider**: unread `reply` and `replyToReply` name their row
- [x] **Provider**: an activity that is read, also through «mark all as read», names no row
- [x] **Provider**: a feed that fails or answers `404` names no row, and the list itself still loads
- [x] **Hub**: `HubController` puts a Group, **MeetingChat** and **Channel** the **Provider** names on **Today** while the row is unread
- [x] **Hub**: after the row is read it leaves **Today**, although the feed still lists the activity as unread
- [x] **Hub**: the feed is read in the background; the shell loop does not wait for it

## Notes

- `replyToReply` names a row. No recorded feed was at hand, so it is open whether Teams also sends it for a **Channel** post the user only took part in. If such rows turn up on **Today**, drop it from `REPLIES` in `crates/xbabel-teams/src/activity_mentions.rs`.
- The feed is read after the first page of the list, on the same background worker. A slow feed delays that refresh, never the shell loop.
- Not checked with a live **Account**.
