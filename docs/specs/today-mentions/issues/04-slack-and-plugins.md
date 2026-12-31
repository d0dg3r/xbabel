# 04: Slack and plugins: what can they report?

**Status:** done

**Blocked by:** 01

**Touches:** crates/xbabel-plugin/src/lib.rs

## Question

- Slack: does the public Web API report unread mentions per **Conversation**?
- Plugins: is an optional field beside `unread_count` in the wire row enough?

## Answer

- Slack: no. `conversations.info` documents `unread_count` and `unread_count_display`, for direct messages only; `users.conversations` documents no read state at all. Neither names a mention. Slack Groups therefore stay off **Today**. Sources: [conversations.info](https://docs.slack.dev/reference/methods/conversations.info/), [users.conversations](https://docs.slack.dev/reference/methods/users.conversations/), read 2026-12-31.
- Plugins: yes. A row of `chat.list_conversations` may carry `"mentioned": true`. A missing field means no mention, so existing plugins stay correct.

## Acceptance criteria

- [x] **Provider** plugin: a row with `mentioned` is named; a row without the field is not
