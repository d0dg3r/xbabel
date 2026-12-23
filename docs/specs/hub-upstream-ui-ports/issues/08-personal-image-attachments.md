# 08: Personal image attachments show inline

**What to build:** A picture attached in a Teams Personal **Conversation** shows in the stream.

**Blocked by:** None (can start immediately)

**Touches:** `crates/xbabel-teams/src/personal_chat.rs`, `crates/xbabel-teams/src/personal_chat/media.rs` (new)

**Status:** ready-for-agent

**Upstream:** `2a92ca37`

A Teams media object needs the token of the page. The Personal **Provider** asks with cookies only and at the bare object address, which is not the picture itself.

- [ ] Teams **Provider** (`xbabel-teams`, Personal): a media object address takes the engine's authenticated download inside the page, a bare object as its original view.
- [ ] Teams **Provider**: every other address takes the path of today and carries no token.
- [ ] Teams **Provider**: an address that only looks like a media object (other host, encoded slashes or dots) gets no token.
- [ ] Teams **Provider**: the 8 MiB limit for stream pictures holds on the new path too.
- [ ] Teams **Provider**: no token reaches Rust, the log, or an error text.
- [ ] **Hub**: a Personal **Conversation** with a picture attachment asks for it once and shows it under the address the message carries.
- [ ] Headless test at the seam each checkbox names.

## Comments

- `personal_chat.rs` is at 1175 lines, so the choice of path lives in the new child module.
- The live proof is ticket 15.
