# 02: The Session health probe leaves the tick

**What to build:** The 15-second round starts a background health probe per running Teams **Session** through the page reader from ticket 01 and applies the health of the last finished probe. A probe still running when the next round starts is not started again.

**Blocked by:** 01

**Touches:** `crates/xbabel-teams/src/session.rs`, `crates/xbabel-app/src/controller/session_lifecycle.rs`, `crates/xbabel-app/src/ui_stage.rs`, `crates/xbabel-app/src/controller/tests/`

**Status:** done

- [x] **Hub**: the 15-second round with a fake page reader that holds its probe returns without waiting for it.
- [x] **Hub**: a **Session** whose probe finishes offline shows as offline after the next round.
- [x] **Hub**: a probe still running is not started a second time; the reader counts one call.
- [x] `ui_stage.rs` no longer calls `session_health` on the tick.
- [x] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.

## Comments

- Review fix (H6/H7): the whole Teams part of the 15-second round is now one **HubController** method, `poll_teams_sessions` (`controller/teams_session_health.rs`), which `ui_stage.rs` calls alone. The synchronous `CdpSessionProbe` is gone; the window rules (sign-in window opens, connected sign-in window closes) take the finished background probe. The fixture starts the **Session** through `open_hub(Interactive)`, so it has a live port. Tests: `the_teams_session_round_returns_while_the_page_reader_holds_a_live_session` (replaces the direct `refresh_teams_session_health` test), `a_session_whose_probe_finds_sign_in_needed_opens_its_window_after_the_next_round`; the offline and not-twice tests drive `poll_teams_sessions`. `stop_session` drops page reads still running (H2).
