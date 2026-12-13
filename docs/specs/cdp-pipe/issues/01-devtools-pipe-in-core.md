# 01: A DevTools pipe in xbabel-core

**What to build:** `xbabel_core::cdp_pipe`: a DevTools connection over Chromium's fd 3/4 pipes, a registry from `DevtoolsId` to pipe, and a spawn that hands Chromium its pipes; the `cdp` helpers run over it. See [spec](../spec.md).

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-core/src/cdp_pipe.rs`, `crates/xbabel-core/src/cdp.rs`, `crates/xbabel-core/src/platform.rs`, `crates/xbabel-core/Cargo.toml`

**Status:** ready-for-agent

- [ ] `xbabel-core` `CdpPipe`: a call gets the answer with its `id`, an error answer becomes an error, and events reach the subscriber of their `sessionId`.
- [ ] `xbabel-core` `CdpPipe`: when the browser end closes, a waiting call fails at once.
- [ ] `xbabel-core` spawn: a real Chromium started on the pipe lists its page target, evaluates in it and navigates it through the `cdp` helpers (skipped without Chromium).

## Comments
