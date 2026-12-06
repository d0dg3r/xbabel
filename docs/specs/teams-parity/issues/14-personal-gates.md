# 14: Personal actions that the library already knows

**What to build:** Personal edit, delete, react, and typing use the personal message transport when a live session is attached. An operation the library still marks unresearched stays a visible gate.

**Blocked by:** 02

**Touches:** `crates/xbabel-teams/src/personal_chat.rs`

**Status:** done

- [x] Provider: Personal edit on a live session stays the visible not-researched gate and does not post.

## Comments

Personal `EditMessage` is still `NotResearched` in chatsvc. A live session therefore keeps the visible gate and sends no post. Send, which is researched, already posts. Delete, react, and typing stay on the same gate until a capture marks them researched.
