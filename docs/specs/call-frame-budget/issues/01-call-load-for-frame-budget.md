# 01: Call load for `frame-budget.sh`

**What to build:** `frame-budget.sh --call` measures the **Hub** under a reproducible **Call** load. It builds with the dev fixtures feature (`screenshot-fixtures`), starts a synthetic connected **Call** through the fixture **Call** **Provider** of readme-screenshots, and walks every **HubSection** as today. The synthetic **Call** delivers three camera streams at 1280×720 and 30 fps plus one screen share, generated as a moving pattern, through the same intake a live **Call** uses (the live event channel, then `flush_call_pictures`). Without `--call` the script behaves as before; the output format stays the same. See [spec](../spec.md).

**Blocked by:** readme-screenshots 05

**Touches:** `crates/xbabel-app/src/controller/screenshot_fixture/`, `crates/xbabel-app/src/main.rs`, `scripts/dev/frame-budget.sh`, `docs/agents/frame-budget.md`

**Status:** done

- [x] `HubController` test: with the synthetic **Call** started, `flush_call_pictures` receives pictures for four streams (three cameras, one screen share).
- [x] The synthetic pictures enter through the same live event channel in `main.rs` that a live **Call** uses; no separate repaint path.
- [x] `frame-budget.sh --call` exits non-zero with one clear line when the build lacks the feature or the **Call** did not connect.
- [x] `frame-budget.sh` without `--call` gives the same output as before.
- [x] `docs/agents/frame-budget.md` documents `--call`, its load and that it needs no second person.
- [x] The baseline run of `frame-budget.sh --call 3 3` is quoted under `## Comments` with `/proc/loadavg`.

## Comments

**2026-12-10, implementer:** Everything but the baseline run is done. The synthetic **Call** is the dev fixtures screen state `call-load` (`controller/screenshot_fixture/call_load.rs`). A background load task sends `LiveTeamsEvent::Call { VideoReady }` into the live event channel of `main.rs`, which it gets through `LiveTeamsBridge::live_event_sender` (feature `screenshot-fixtures` only), so `main.rs` did not change. Test: `controller::screenshot_fixture::tests::call_load_delivers_three_cameras_and_a_screen_share_to_flush_call_pictures`. The argument handling and the failure paths were checked with a fake `FRAME_BIN` and no app start: no feature gives exit 3 and `frame-budget --call: this build lacks the dev fixtures (feature screenshot-fixtures)`, no Teams Org **Account** gives exit 3 and `frame-budget --call: the synthetic Call did not connect (xbabel-screen-state call-load: no Teams Org account; ignored)`, and without `--call` the output matched the old script line for line.

**Open for the owner:** the baseline run starts the real app with your configuration and opens a window on the desktop, so the agent did not run it. Run it on an idle machine and quote the output here with the load:

```bash
cd <checkout of this branch> && cat /proc/loadavg && ./scripts/dev/frame-budget.sh --call 3 3; cat /proc/loadavg
```

It needs one Teams Org **Account** in the configuration (the fixture **Call** joins the first one).

**Baseline (2026-12-10 23:41, orchestrator on the owner's desktop, owner's real configuration).** App prebuilt with `--features screenshot-fixtures`; no cargo and no other `xbabel-app` running. Load was high from an unrelated home-wide `rg` over CIFS shares, almost all I/O wait: `/proc/loadavg` before `15.69 16.04 16.30`, after `18.30 16.85 16.57`; `vmstat` 2 us / 2 sy / 67 id / 29 wa on 20 cores. The log shows `xbabel-call-load connected streams=4`.

```
$ ./scripts/dev/frame-budget.sh --call 3 3
frame-budget: 81s, 3s per section, log /tmp/claude-1000/s/700830841810/scratchpad/frames-call.log
section    frames  draw p50  draw p95  draw max  gap p95  gap max
Today         363      6.4       7.9      11.4     40.0     43.6
Calendar      584      5.5       7.4      17.0     39.3     44.4
Chats         776      4.3       5.4      17.3     36.6     44.8
Groups        768      4.1       5.2       8.1     36.8     58.0
Channels      791      2.9       3.7       8.5     38.0     46.4
Personen      792      2.1       2.8       4.0     38.8     47.4
Calls         564      5.7      13.6      19.0     28.1     38.1
Drafts        493      2.0       3.1       4.4     39.4    102.1
Settings      321      8.1       9.7      16.3     41.9     42.3
all          5452      3.7      10.2      19.0     38.9    102.1

worst frames (t s, section, draw ms, gap ms):
    23.21  Drafts         2.4    102.1
    10.12  Groups         2.0     58.0
    63.00  Groups         7.0     43.2
    72.50  Calls         12.0     38.1
    80.73  Settings       8.0     42.1
    53.02  Settings       8.1     42.0
    51.49  Settings       8.1     42.0
    79.05  Settings       8.2     41.9
    74.00  Calls         13.0     37.0
    65.53  Groups         5.2     44.9

RED: draw p95 10.2 ms (budget 16 ms), 1 stalls over 100 ms outside drawing
```

Reading: under the synthetic load, draw stays inside the budget in every section (Calls p95 13.6 ms, all p95 10.2 ms); the only red mark is one 102 ms gap in Drafts. The 107 ms per frame measured during a real Teams Org **Call** is **not** reproduced by pictures arriving through `flush_call_pictures` alone. Ticket 02 should look at what a real **Call** adds beyond the picture path (media runtime work on the UI side, event volume other than `VideoReady`, picture sizes/formats) and may need one real-**Call** measurement to attribute.

