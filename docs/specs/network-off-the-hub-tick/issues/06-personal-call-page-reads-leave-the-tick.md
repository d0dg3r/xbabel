# 06: The Teams Personal call page reads leave the tick

**What to build:** Measured on the integration tip after tickets 01–04 (2026-12-09, `frame-budget.sh 3 3`): the 15-second round still stalls 1.1–6.3 s in `poll_calls`. The Teams Personal call **Provider** runs two page scripts on the caller per round: `take_incoming_offer` → `poll_progress` (`last_progress`, which also puts the page listener back) and `page_call_ended` → `observe_page_call` (`call_controls_open`). Both move into the background in the begin / pending / take shape: the **Provider** starts the next page read as soon as the last one finished, and the **Hub** takes a finished offer or a finished call end on every tick, so a ring shows no later than it does today.

**Blocked by:** 01, 02, 03 (and the review fixes on `hub_tick.rs` / `ui_stage.rs`)

**Touches:** `crates/xbabel-teams/src/personal_call.rs`, `crates/xbabel-app/src/controller/chats/call_from_chat.rs`, `crates/xbabel-app/src/hub_tick.rs`, `crates/xbabel-app/src/ui_stage.rs`, tests

**Status:** ready-for-agent

- [ ] **Provider** (Teams Personal): with a page exchange that holds its answer, `take_incoming_offer` and `page_call_ended` return without waiting for the page.
- [ ] **Provider** (Teams Personal): a progress body the background read finished yields the incoming offer on the next take; a page read still running is not started again.
- [ ] **Hub**: a ring the Personal **Provider** finished reading shows as an incoming **Call** on the next tick, not only on the next 15-second round.
- [ ] **Hub**: a call end the page read finished ends the **Call** on the next tick.
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.
