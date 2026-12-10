# 05: Teams Org ringback when Teams says `noRingBack`

**What to build:** Bug from a live test on 2026-12-10: the user placed a Teams Org 1:1 **Call** from «TH - Ich» to an external Teams Org user in another tenant (Teams shows him as «External unfamiliar»), who answered on a phone. While the **Call** rang out, PipeWire showed only the engine's `WEBRTC VoiceEngine` stream and no `pw-cat` stream: the **Hub** asked for no ringback and the user heard nothing. Ticket 02 had the engine withhold `Ringing` when a provisional answer says `noRingBack`, on the assumption that the network then plays its own ringback. The engine never applies a provisional answer's SDP, so no early media can reach the user. A network ringback that never plays must not silence the **Hub**. The engine now reports `Ringing` for every provisional answer and every `progress` callback with status `ringing`. The spec's mapping table, story 4, and the decision «Only a network ringback that plays keeps the Hub quiet» say so. See [spec](../spec.md).

**Blocked by:** 02

**Touches:** `vendor/teams-engine/crates/calling/src/trouter_events.rs`, `vendor/teams-engine/crates/calling/src/call/signaling_loop.rs`, `vendor/teams-engine/crates/calling/src/call/setup.rs`

**Status:** ready-for-human

- [x] Teams **Provider**: an engine provisional answer with `noRingBack` yields `CallProgress::Ringing` from the Teams Org call mapping. Test: `an_engine_provisional_answer_with_no_ring_back_yields_ringing` in `crates/xbabel-teams/tests/org_call_tone_signals.rs` (it replaces the characterization test from ticket 02).
- [x] Teams **Provider**: a `progress` callback with status `ringing` after a `noRingBack` answer yields `CallProgress::Ringing`. Test: `a_ringing_progress_after_a_no_ring_back_answer_yields_ringing` (same file; replaces ticket 02's review-fix test).
- [x] After a Teams Org provisional answer with `noRingBack`, `HubController` asks the stand-in computer for the ringback. Test: `a_teams_org_provisional_answer_with_no_ring_back_asks_for_the_ringback` in `crates/xbabel-app/src/controller/call_sounds/tests.rs`.
- [ ] **Manual:** A person places a Teams Org 1:1 **Call** to the external callee from the bug report and hears the ringback on the saved headset until he answers; `pw-dump | rg pw-cat` shows one `pw-cat` stream while it rings. The result is noted under `## Comments`.

## Comments

- 2026-12-10: Diagnosis. The code proves the defect: the provisional-answer branch of the signaling loop never sets a remote description, so `noRingBack` always meant silence. The code cannot prove that this callee's provisional answer carried `noRingBack`: the engine timeline is not written to disk by xbabel. Two other causes also fit the PipeWire log and stay open until a capture: (a) `POST epconv` answered so late that the provisional answer was only read after the user hung up (the engine reads callbacks only after the invitation and `updateEndpointState` steps), see ticket 06; (b) the provisional answer came with `fromMixer: true`, which the provisional-answer branch skips without reporting `Ringing`. Capture for the manual check: start xbabel with `CALLING_TRACE=1` (the engine timeline goes to stdout), place the **Call**, let it ring about 15 s, hang up, and keep the lines `POST epconv`, `Trouter mediaAnswer`, `provisional answer`, `Trouter progress`, `POST leave`, `leave failed` (redact SDP and tokens).
- 2026-12-10: Red evidence. Provider test before the fix: `left: []`, `right: [Progress(Ringing)]`. The **Hub** test went red against the old engine rule (restored temporarily for that run) and green with the fix.
