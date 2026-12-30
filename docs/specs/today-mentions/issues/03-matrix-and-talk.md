# 03: Matrix and Nextcloud Talk report mentions

**Status:** ready-for-agent

**Blocked by:** 01

**Touches:** crates/xbabel-matrix/src/lib.rs, crates/xbabel-talk/src/lib.rs

## What to build

Both servers count mentions for us. Matrix gives a highlight count beside the notification count we already read (`unread_notification_counts`). Talk marks a room with an unread mention in the room list we already load. Check the field names against the current upstream documentation first.

## Acceptance criteria

- [ ] **Provider** Matrix: a room with a highlight count above zero is named
- [ ] **Provider** Talk: a room with an unread direct mention is named; a mention of everybody is not, when the server tells them apart
- [ ] **Hub**: `HubController` puts both on **Today**
- [ ] No extra request: the values come from the answers the list refresh already gets
