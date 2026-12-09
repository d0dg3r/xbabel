# 06: The Teams Personal call page reads leave the tick

**What to build:** Measured on the integration tip after tickets 01–04 (2026-12-09, `frame-budget.sh 3 3`): the 15-second round still stalls 1.1–6.3 s in `poll_calls`. The Teams Personal call **Provider** runs two page scripts on the caller per round: `take_incoming_offer` → `poll_progress` (`last_progress`, which also puts the page listener back) and `page_call_ended` → `observe_page_call` (`call_controls_open`). Both move into the background in the begin / pending / take shape: the **Provider** starts the next page read as soon as the last one finished, and the **Hub** takes a finished offer or a finished call end on every tick, so a ring shows no later than it does today.

**Blocked by:** 01, 02, 03 (and the review fixes on `hub_tick.rs` / `ui_stage.rs`)

**Touches:** `crates/xbabel-teams/src/personal_call.rs`, `crates/xbabel-app/src/controller/chats/call_from_chat.rs`, `crates/xbabel-app/src/hub_tick.rs`, `crates/xbabel-app/src/ui_stage.rs`, tests

**Status:** done

- [x] **Provider** (Teams Personal): with a page exchange that holds its answer, `take_incoming_offer` and `page_call_ended` return without waiting for the page.
- [x] **Provider** (Teams Personal): a progress body the background read finished yields the incoming offer on the next take; a page read still running is not started again.
- [x] **Hub**: a ring the Personal **Provider** finished reading shows as an incoming **Call** on the next tick, not only on the next 15-second round.
- [x] **Hub**: a call end the page read finished ends the **Call** on the next tick.
- [x] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.

## Comments

- Seam: `PersonalPageReads` (`Send + Sync`) in `xbabel-teams` `personal_call/page_reads.rs` holds the two page reads (`last_progress`, `call_controls_open`); they left `PersonalPageExchange`, which keeps the user commands. `LivePersonalCallTransport::with_page_reads` attaches them (`from_session` attaches `SessionPageReads`). Each read runs as one background read: a take answers what the last read finished and starts the next one; a read still running is not started again. `CallProvider` is unchanged; non-Teams Providers keep the defaults (no offer, no page call end). `held_personal_page_reads` is the test fake (holds until the test answers).
- The **Hub**: `poll_calls` moves from the 15-second round (`ui_stage.rs`) to the tick (`hub_tick.rs` `poll_call_rings`), with the desktop note for a ring. The round keeps `follow_call_state`.
- Tests (Provider): `crates/xbabel-teams/tests/personal_call_page_reads.rs` — `taking_an_incoming_offer_returns_while_the_page_holds_its_answer`, `asking_whether_the_page_call_ended_returns_while_the_page_holds_its_answer`, `a_progress_frame_the_background_read_finished_is_the_offer_of_the_next_take` and `a_progress_read_still_running_is_not_started_again` (both passed on first run; a temporary mutation — drop the finished answer / restart a running read — turned each red, then reverted).
- Tests (**Hub**): `controller/chats/tests/personal_call_rings.rs` — `a_ring_the_personal_page_read_finished_shows_on_the_next_tick`, `the_tick_takes_the_call_page_reads_and_the_round_does_not` (source check of `hub_tick.rs` and `ui_stage.rs`), `a_call_end_the_page_read_finished_ends_the_call_on_the_next_tick` (passed on first run; a temporary mutation ignoring a finished closed-controls read turned it red, then reverted). The page-progress Hub tests from `call_media.rs` and `chat_list.rs` moved here and drive held page reads.
- The Personal page reads now run back to back while a Personal Call Provider is on a live page (one of each kind at a time), not once per 15 s.
