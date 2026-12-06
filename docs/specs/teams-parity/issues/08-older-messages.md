# 08: Older messages in the open Conversation

**What to build:** The open Org **Conversation** can load the previous message page. The Hub exposes that as another page of lines.

**Blocked by:** None

**Touches:** `crates/xbabel-teams/src/org_chat.rs`, `crates/xbabel-core/src/contracts.rs`, `crates/xbabel-app/src/controller/chats.rs`

**Status:** done

- [x] Provider: asking for the older page returns the lines before the current anchor.
- [x] Hub: loading older lines prepends them on the open **Conversation**.
