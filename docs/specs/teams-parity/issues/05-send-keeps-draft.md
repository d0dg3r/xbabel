# 05: A failed send keeps the draft

**What to build:** When send fails, the Hub keeps the draft text and surfaces the error. A successful live post still clears it.

**Blocked by:** None

**Touches:** `crates/xbabel-app/src/controller/chats.rs`

**Status:** done

- [x] Hub: a rejected send leaves the composer text available and sets the chat error.
