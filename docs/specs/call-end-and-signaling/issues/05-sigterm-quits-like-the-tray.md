# 05: SIGTERM quits like the tray

**What to build:** A SIGTERM takes the tray quit path: hang up the active **Call**, give the hangup its ticks, then end the process. On Linux, Chromium children are spawned with a parent-death signal, so they end with the **Hub** (audit A11). See [spec](../spec.md).

**Blocked by:** 02

**Touches:** `crates/xbabel-app/src/controller/chats/hub_tray.rs`, `crates/xbabel-app/src/hub_tick.rs`, `crates/xbabel-app/src/main.rs`, `crates/xbabel-core/src/platform.rs`, the Teams session Chromium spawn

**Status:** ready-for-agent

- [ ] `HubController`: `request_quit` with an active **Call** hangs up and the process end becomes due only after the hangup ticks; without a **Call** it is due at once. The tray «Beenden» uses it.
- [ ] Shell: the termination flag a SIGTERM sets is taken by the function the shell tick calls and runs `request_quit` once.
- [ ] `xbabel-core`/Teams session: on Linux the Chromium command is spawned with a parent-death signal (checked on the built command).
