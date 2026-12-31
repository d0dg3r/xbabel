# 03: Matrix and Nextcloud Talk report mentions

**Status:** done

**Blocked by:** 01

**Touches:** crates/xbabel-matrix/src/lib.rs, crates/xbabel-talk/src/lib.rs

## What to build

Both servers count mentions for us. Matrix gives a highlight count beside the notification count we already read (`unread_notification_counts`). Talk marks a room with an unread mention in the room list we already load. Check the field names against the current upstream documentation first.

## Acceptance criteria

- [x] **Provider** Matrix: a room with a highlight count above zero is named
- [x] **Provider** Talk: a room with an unread direct mention is named; a mention of everybody is not, when the server tells them apart
- [x] **Hub**: `HubController` puts both on **Today**
- [x] No extra request: the values come from the answers the list refresh already gets

## Notes

- Matrix counts a mention of the whole room as a highlight too, and the count does not tell them apart. Such a room does appear on **Today**.
- Talk: `unreadMentionDirect` (capability `direct-mention-flag`, since Talk 13) leaves out `@all`. An older server sends `unreadMention` only; there a mention of everybody counts.
- Sources: [conversation](https://nextcloud-talk.readthedocs.io/en/latest/conversation/) and [capabilities](https://nextcloud-talk.readthedocs.io/en/latest/capabilities/), read 2026-12-31.
