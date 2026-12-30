# 02: Teams Personal reports mentions and replies

**Status:** ready-for-agent

**Blocked by:** 01

**Touches:** crates/xbabel-teams/src/personal_chat

## What to build

The same for a Teams Personal **Account**. Its feed lives on the consumer host; the engine has the address (`personal::hosts::activity_feed_url`) and takes it through `ActivityFeed::with_conversation_url`. Needs the personal layer of wave 3 (merged to `main` on 2026-12-30).

## Acceptance criteria

- [ ] **Provider**: a personal Group with an unread mention of the user is named
- [ ] **Provider**: the request passes the page's list of allowed addresses, by exact path
- [ ] **Hub**: `HubController` puts that Group on **Today**
