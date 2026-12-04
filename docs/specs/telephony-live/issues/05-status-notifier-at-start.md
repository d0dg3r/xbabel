# 05: StatusNotifier at start

**What to build:** The Linux **Hub** start installs a StatusNotifier tray. With no session bus, that tray surfaces the tray-missing sentence from ticket 01, and the **Hub** still places a **Call**. Tray state and tray actions stay the ones the **Hub** already drives. The test does not open a real bus.

**Blocked by:** 01: Missing desktop at start

**Touches:** `crates/xbabel-app/src/main.rs`, `crates/xbabel-app/src/linux_tray.rs`

**Status:** ready-for-agent

- [ ] The Linux **Hub** start installs a StatusNotifier tray and drives it with the **Hub** tray state.
- [ ] With no session bus, the **Hub** reports the tray-missing sentence from ticket 01 and still places a **Call**. The recording tray double remains the double for tray-state tests.
- [ ] Headless test on `HubController` for the missing-bus sentence. The test does not open a session bus.
