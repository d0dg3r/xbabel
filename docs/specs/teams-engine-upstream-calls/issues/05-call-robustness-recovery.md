# 05: Call robustness: recovery, relay and joining

**What to build:** An established **Call** recovers after an ICE failure, uses the fastest Teams media relay, asks the encoder for key frames instead of a resolution nudge, finishes joining a meeting when the callback socket died, ends the engine side at once on hang up, logs the call connection's drops and reconnects to the diagnostics log, and asks for a new sign-in instead of blaming the connection when the **Session** expired. See [spec](../spec.md).

**Blocked by:** 04, 02

**Touches:** `vendor/teams-engine/crates/calling/src/engine.rs`, `vendor/teams-engine/crates/calling/src/relay.rs`, `vendor/teams-engine/crates/calling/src/send_control.rs`, `vendor/teams-engine/crates/calling/src/video_send.rs`, `vendor/teams-engine/crates/calling/src/call/setup.rs`, `vendor/teams-engine/crates/calling/src/call/mod.rs`, `vendor/teams-engine/crates/calling/src/call/media_ticks.rs`, `vendor/teams-engine/crates/calling/src/call/signaling_loop.rs`, `vendor/teams-engine/crates/calling/src/call/peer_sdp.rs`, `vendor/teams-engine/crates/calling/src/call/escalation.rs`, `vendor/teams-engine/crates/calling/src/call/commands.rs`, `vendor/teams-engine/vendor/webrtc-sys/src/rtp_sender.*`, `vendor/teams-engine/vendor/webrtc-sys/include/livekit/rtp_sender.h`, `vendor/teams-engine/vendor/libwebrtc/src/rtp_sender.rs`, `vendor/teams-engine/vendor/libwebrtc/src/native/rtp_sender.rs`, `vendor/teams-engine/crates/chatsvc/src/realtime/`, `vendor/teams-engine/crates/chatsvc/src/lib.rs`, `vendor/teams-engine/crates/session/src/error.rs`

**Status:** done

**Upstream commits:**

- `f119fa30` fix(calling): recover an established call after ICE failure (#222)
- `4f3d4027` fix(calling): pick the fastest Teams media relay automatically instead of hardcoding Europe (#316)
- `73a80c66` fix(calls): ask the encoder for key frames instead of a resolution nudge (#505)
- `c8cc7489` fix(calls): joining a meeting no longer stays on Joining when the callback socket died (#364)
- `ea9deb0b` fix(calls): the call connection's drops and reconnects show in the diagnostics log (#453)
- `0615e92f` fix(calls): hanging up closes the call window at once (#551)
- `112dac3a` fix(calls): a call asks for a new sign-in instead of blaming the connection (#1160)

- [x] Teams Org **Provider**: an expired-**Session** error from the engine maps to the **Hub**'s existing sign-in request, not to a connection error; red test first at the Teams **Provider** seam if the mapping changes.
- [x] Our hang-up and cancel behaviour (call-end-and-signaling: hang up always ends locally) stays green.
- [x] Every upstream commit listed here is in the tree as one cherry-pick with paths under `vendor/teams-engine`, the upstream subject kept and an `Upstream: <sha>` trailer; its own tests run and pass in our tree (**Provider** seam: the `calling` / `session` / `chatsvc` crate tests).
- [x] Each listed commit's ledger row says `taken`, `adapted` (what changed) or `skipped` (why).
- [x] Our local engine behaviour stays green: ScreenViewer modalities, screen line stays one line, Personal signalling, ring and cancel, Transcript tap.
- [x] `./scripts/quality-gate.sh` and `./scripts/check-agent-guardrails.sh` green.

## Comments

- 7 upstream commits in ticket order, each one commit with its upstream subject, author and an `Upstream:` trailer. `IMPORT_SHA` stays `cbff89cc`.
- `f119fa30` `adapted`: hand-merged because `Change` keeps our `Hold` and `Resume` and `offer_same_peer` still takes the peer session. `IceRestart` and `restart_ice` are in; ticket 04 deferrals (`8435748a`, `aac08478`, `650c0754`, `ee2d6e88`, `08473cd8`) restored as far as this pick needed, including mixer tests using `IceRestart` and drive-loop `restart_ready`. ICE tests missing first. ScreenViewer modalities and the unfolded screen line stayed.
- `4f3d4027` `adapted`: calling part applied clean; docs/research is not vendored. Relay tests passed.
- `73a80c66` `taken`: applied clean; key-frame lifecycle test passed.
- `c8cc7489` `adapted`: native Trouter keeps `AuthRefused`; no Personal app skip. Liveness tests passed.
- `ea9deb0b` `adapted`: calling part applied; app-state is not vendored. Callback-socket status stays off **Hub** Call events; red test first at the **Provider** seam.
- `0615e92f` `adapted`: hang-up ends locally first, then cancels a pending invitation. Hang-up and cancel tests stayed green.
- `112dac3a` `adapted`: session helper applied; app-state and locales are not vendored. Expired-**Session** engine error keeps the **Hub** sign-in text; red test first at the Teams **Provider** seam (`an_expired_session_from_the_call_engine_maps_to_the_hub_sign_in_request`).
- After every pick the ScreenViewer / ScreenSharer modality tests, the screen-line-stays-one-line test, Personal signalling, ring and cancel, and the Transcript tap stayed green.
- `./scripts/quality-gate.sh` and `./scripts/check-agent-guardrails.sh` green. Integration tip stayed `2e59cb5e5`.
