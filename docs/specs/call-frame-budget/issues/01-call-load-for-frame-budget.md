# 01: Call load for `frame-budget.sh`

**What to build:** `frame-budget.sh --call` measures the **Hub** under a reproducible **Call** load. It builds with the dev fixtures feature (`screenshot-fixtures`), starts a synthetic connected **Call** through the fixture **Call** **Provider** of readme-screenshots, and walks every **HubSection** as today. The synthetic **Call** delivers three camera streams at 1280×720 and 30 fps plus one screen share, generated as a moving pattern, through the same intake a live **Call** uses (the live event channel, then `flush_call_pictures`). Without `--call` the script behaves as before; the output format stays the same. See [spec](../spec.md).

**Blocked by:** readme-screenshots 05

**Touches:** `crates/xbabel-app/src/controller/screenshot_fixture/`, `crates/xbabel-app/src/main.rs`, `scripts/dev/frame-budget.sh`, `docs/agents/frame-budget.md`

**Status:** ready-for-human

- [x] `HubController` test: with the synthetic **Call** started, `flush_call_pictures` receives pictures for four streams (three cameras, one screen share).
- [x] The synthetic pictures enter through the same live event channel in `main.rs` that a live **Call** uses; no separate repaint path.
- [x] `frame-budget.sh --call` exits non-zero with one clear line when the build lacks the feature or the **Call** did not connect.
- [x] `frame-budget.sh` without `--call` gives the same output as before.
- [x] `docs/agents/frame-budget.md` documents `--call`, its load and that it needs no second person.
- [ ] The baseline run of `frame-budget.sh --call 3 3` is quoted under `## Comments` with `/proc/loadavg`.

## Comments

**2026-12-10, implementer:** Everything but the baseline run is done. The synthetic **Call** is the dev fixtures screen state `call-load` (`controller/screenshot_fixture/call_load.rs`). A background load task sends `LiveTeamsEvent::Call { VideoReady }` into the live event channel of `main.rs`, which it gets through `LiveTeamsBridge::live_event_sender` (feature `screenshot-fixtures` only), so `main.rs` did not change. Test: `controller::screenshot_fixture::tests::call_load_delivers_three_cameras_and_a_screen_share_to_flush_call_pictures`. The argument handling and the failure paths were checked with a fake `FRAME_BIN` and no app start: no feature gives exit 3 and `frame-budget --call: this build lacks the dev fixtures (feature screenshot-fixtures)`, no Teams Org **Account** gives exit 3 and `frame-budget --call: the synthetic Call did not connect (xbabel-screen-state call-load: no Teams Org account; ignored)`, and without `--call` the output matched the old script line for line.

**Open for the owner:** the baseline run starts the real app with your configuration and opens a window on the desktop, so the agent did not run it. Run it on an idle machine and quote the output here with the load:

```bash
cd <checkout of this branch> && cat /proc/loadavg && ./scripts/dev/frame-budget.sh --call 3 3; cat /proc/loadavg
```

It needs one Teams Org **Account** in the configuration (the fixture **Call** joins the first one).
