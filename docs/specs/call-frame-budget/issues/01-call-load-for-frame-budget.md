# 01: Call load for `frame-budget.sh`

**What to build:** `frame-budget.sh --call` measures the **Hub** under a reproducible **Call** load. It builds with the dev fixtures feature (`screenshot-fixtures`), starts a synthetic connected **Call** through the fixture **Call** **Provider** of readme-screenshots, and walks every **HubSection** as today. The synthetic **Call** delivers three camera streams at 1280×720 and 30 fps plus one screen share, generated as a moving pattern, through the same intake a live **Call** uses (the live event channel, then `flush_call_pictures`). Without `--call` the script behaves as before; the output format stays the same. See [spec](../spec.md).

**Blocked by:** readme-screenshots 05

**Touches:** `crates/xbabel-app/src/controller/screenshot_fixture/`, `crates/xbabel-app/src/main.rs`, `scripts/dev/frame-budget.sh`, `docs/agents/frame-budget.md`

**Status:** ready-for-agent

- [ ] `HubController` test: with the synthetic **Call** started, `flush_call_pictures` receives pictures for four streams (three cameras, one screen share).
- [ ] The synthetic pictures enter through the same live event channel in `main.rs` that a live **Call** uses; no separate repaint path.
- [ ] `frame-budget.sh --call` exits non-zero with one clear line when the build lacks the feature or the **Call** did not connect.
- [ ] `frame-budget.sh` without `--call` gives the same output as before.
- [ ] `docs/agents/frame-budget.md` documents `--call`, its load and that it needs no second person.
- [ ] The baseline run of `frame-budget.sh --call 3 3` is quoted under `## Comments` with `/proc/loadavg`.
