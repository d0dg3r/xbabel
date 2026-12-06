# 13: Pins, mute, and hidden Conversations

**What to build:** A pinned Org **Conversation** stays at the top of the Hub list. A muted one does not raise a sound. A hidden one leaves the list.

**Blocked by:** None

**Touches:** `crates/xbabel-teams/src/org_chat.rs`, `crates/xbabel-core/src/domain.rs`, `crates/xbabel-app/src/controller/chats.rs`

**Status:** done

- [x] Provider: the listing marks pinned, muted, and hidden **Conversation**s.
- [x] Hub: a hidden **Conversation** is absent from the list and a pinned one sorts first.
