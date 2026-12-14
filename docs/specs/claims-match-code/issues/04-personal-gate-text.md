# 04: The Personal gate says the Session is not ready

**What to build:** The text for a Teams Personal **Call** that cannot start yet names the **Session**, not «Welle 2» (C7). See [spec](../spec.md).

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-app/src/controller/catalog.rs`, `crates/xbabel-app/src/controller/chats/call_from_chat.rs`

**Status:** done

- [x] German and English text without «Welle 2» or «teams.live.com».

## Comments

Done. `personal_call_not_ready` (renamed from `personal_call_wave2_unavailable`): «Teams Personal kann X noch nicht anrufen: die Teams-Personal-Session ist noch nicht bereit» / «Teams Personal cannot call X yet: its Session is not ready». Four older tests that checked «Welle 2» now check the new text.
