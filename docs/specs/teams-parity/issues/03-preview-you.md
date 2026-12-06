# 03: List preview marks my last line

**What to build:** When the last line of a **Conversation** is from me, the Hub list preview starts with «Du:» or «You:» for the active **InterfaceLanguage**.

**Blocked by:** None

**Touches:** `crates/xbabel-app/src/controller/chats.rs`, `crates/xbabel-core/src/domain.rs`

**Status:** done

- [x] Hub: the list preview of a **Direct** whose last line is mine starts with the language prefix.
