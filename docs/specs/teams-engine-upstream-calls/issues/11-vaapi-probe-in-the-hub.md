# 11: VA-API probe runs in its own process in the Hub

**What to build:** Since ticket 09 the engine encodes and decodes call video through VA-API on Linux. Upstream checks each DRM node in a child process, so a broken driver that crashes the check cannot take the app down, and falls back to software. That check is switched on in upstream's own app `main`, which we do not vendor, so in xbabel a broken driver can still crash the **Hub** at the first **Call**. This ticket switches it on in the **Hub** and keeps the probe off the async runtime in the Jitsi **Provider**. See [spec](../spec.md), user story 32, and ticket 09's Comments.

**Blocked by:** 09

**Touches:** `crates/xbabel-app/src/main.rs`, `crates/xbabel-jitsi/src/media.rs`, `crates/xbabel-jitsi/src/live_ports.rs`, `crates/xbabel-teams/src/org_call.rs`

**Status:** ready-for-agent

- [ ] **Hub** start (`xbabel-app` `main`): when the process is started with the engine's probe flag (`calling::vaapi_probe::PROBE_FLAG`), it runs only the probe and exits with its result, before any window, tray or **Provider** starts; otherwise `main` calls `calling::vaapi_probe::install_subprocess_probe()` before the first **Call** can build a peer connection factory. Headless test at the seam `main` calls (a function `main` delegates to), red first.
- [ ] A probe child that crashes or hangs leaves the **Hub** running, and the engine uses software video: test with a probe command that aborts, at the same seam.
- [ ] Jitsi **Provider** (`xbabel-jitsi`): the first `shared_factory()` on an async path (`media::answer`, the device lists in `live_ports`) runs off the Tokio worker (`spawn_blocking` or an already-built factory); red test first at the Jitsi **Provider** seam.
- [ ] Teams Org **Provider** (`xbabel-teams`): the same for its `shared_factory()` call on an async path, or a note why it is already off the worker.
- [ ] Ledger rows for `c6378470` and `d61e5885` say the probe is active in the **Hub**.
- [ ] `./scripts/quality-gate.sh` and `./scripts/check-agent-guardrails.sh` green.
