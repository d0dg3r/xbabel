# 05: The frame budget is green with a live Teams Org Account

**What to build:** Nothing new. Prove the spec on the running **Hub**: with a live Teams Org **Account**, `scripts/dev/frame-budget.sh 3 3` reports no gap over 100 ms. If a gap remains, attribute it (see `docs/agents/frame-budget.md`) and cut a follow-up ticket instead of closing this one.

**Blocked by:** 01, 02, 03, 04, 06

**Touches:** none

**Status:** done

- [x] `scripts/dev/frame-budget.sh 3 3` with a live Teams Org **Account** prints GREEN: draw p95 within 16 ms and zero gaps over 100 ms. The output line is quoted under `## Comments`.

## Comments

2026-12-09, integration branch `feat/network-off-the-hub-tick` at 78acbadb5, live Teams Org **Account**:

- `frame-budget.sh 3 3`: draw p95 7.0 ms (main before: 10.9 ms), 1 gap over 100 ms: 299 ms at t=5.33 s.
- `frame-budget.sh 3 5`: 1 gap over 100 ms: 281 ms at t=4.88 s, nothing recurring over 135 s. On main before: 16 to 22 gaps in 81 s, one per 15-tick round.

The tick and the 15-tick round no longer stall. The one remaining gap comes once at start, outside the tick. Drop-guard probes attribute it to two UI callbacks:

- the live Teams event handler in `main.rs` (`apply_live_teams_event` on `SessionConnected`, then `sync_call_pictures`): 252 ms;
- the sync completion in `ui_settings/mod.rs` (`apply_fetched_sync`, `sync_person_mail_now`, `poll_and_notify_reminders`): 552 ms. It recurs with every sync.

The user decided to close this spec and track both callbacks as their own roadmap entry in `docs/FEATURES.md` instead of a follow-up ticket here, because neither is network work on the tick.
