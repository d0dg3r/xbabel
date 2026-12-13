# 05: SIGTERM quits like the tray

**What to build:** A SIGTERM takes the tray quit path: hang up the active **Call**, give the hangup its ticks, then end the process. (audit A11, first half). See [spec](../spec.md).

**Blocked by:** 02

**Touches:** `crates/xbabel-app/src/controller/chats/hub_tray.rs`, `crates/xbabel-app/src/hub_tick.rs`, `crates/xbabel-app/src/hub_tick/termination.rs`, `crates/xbabel-app/Cargo.toml`

**Status:** done

- [x] `HubController`: `request_quit` with an active **Call** hangs up and the process end becomes due only after the hangup ticks; without a **Call** it is due at once. The tray «Beenden» uses it.
- [x] Shell: the termination flag a SIGTERM sets is taken by the function the shell tick calls and runs `request_quit` once.

Out of scope: a parent-death signal for Chromium. `PR_SET_PDEATHSIG` fires when the spawning OS task ends, not the process, and each Teams session spawns Chromium from its own worker task, so the browser would die with that worker, not with the **Hub**. A clean SIGTERM now hangs up and ends the **Hub** in order; a killed **Hub** still leaves Chromium behind (audit A11, second half, stays open).

## Comments

Done. The tray Quit row now calls `HubController::request_quit`. `hub_tick/termination.rs` installs a SIGTERM handler on the first tick that only stores an atomic flag; `poll_termination` takes it and calls `request_quit` once. `libc` added to `xbabel-app` for unix. Tests in `controller/call_end_tests.rs` and `termination.rs`, RED against stubs. The parent-death signal is out of scope (see above).
