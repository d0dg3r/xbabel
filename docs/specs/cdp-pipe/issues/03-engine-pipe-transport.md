# 03: The Teams Engine talks over the pipe

**What to build:** `PipeTransport` implements the engine's `session::Transport` over a `CdpPipe`, and the **Hub** connects Teams library **Session**s through it. See [spec](../spec.md).

**Blocked by:** 01

**Touches:** `crates/xbabel-teams/src/pipe_transport.rs`, `crates/xbabel-teams/src/library_sessions.rs`, `crates/xbabel-app/src/controller/session_lifecycle.rs`

**Status:** ready-for-agent

- [ ] `xbabel-teams` `PipeTransport` tab pump: a `TabControl` call on a real Chromium page returns its result, and a page event arrives as a `TabEvent` (skipped without Chromium).
- [ ] `xbabel-teams` `PipeTransport` tab pump: an error answer becomes the engine's `Error::Cdp`.
- [ ] `HubController` session start: the library **Session** connects through `TeamsLibrarySession::connect_pipe`.

## Comments
