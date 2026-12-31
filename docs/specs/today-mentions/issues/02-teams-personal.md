# 02: Teams Personal reports mentions and replies

**Status:** done

**Blocked by:** 01

**Touches:** crates/xbabel-teams/src/personal_chat

## What to build

The same for a Teams Personal **Account**. Its feed lives on the consumer host; the engine has the address (`personal::hosts::activity_feed_url`) and takes it through `ActivityFeed::with_conversation_url`. Needs the personal layer of wave 3 (merged to `main` on 2026-12-30).

## Acceptance criteria

- [x] **Provider**: a personal Group with an unread mention of the user is named
- [x] **Provider**: the request passes the page's list of allowed addresses, by exact path
- [x] **Hub**: `HubController` puts that Group on **Today**

## Notes

- The feed is read with every list refresh. The address passes because the page's list allows `teams.live.com` as a host; the provider test pins the exact path.
- Not checked with a live **Account**.
