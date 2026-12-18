# 05: Call robustness: recovery, relay and joining

**What to build:** An established **Call** recovers after an ICE failure, uses the fastest Teams media relay, asks the encoder for key frames instead of a resolution nudge, finishes joining a meeting when the callback socket died, ends the engine side at once on hang up, logs the call connection's drops and reconnects to the diagnostics log, and asks for a new sign-in instead of blaming the connection when the **Session** expired. See [spec](../spec.md).

**Blocked by:** 04, 02

**Touches:** `vendor/teams-engine/crates/calling/src/engine.rs`, `vendor/teams-engine/crates/calling/src/relay.rs`, `vendor/teams-engine/crates/calling/src/send_control.rs`, `vendor/teams-engine/crates/calling/src/video_send.rs`, `vendor/teams-engine/crates/calling/src/call/setup.rs`, `vendor/teams-engine/crates/calling/src/call/mod.rs`, `vendor/teams-engine/crates/calling/src/call/media_ticks.rs`, `vendor/teams-engine/crates/calling/src/call/signaling_loop.rs`, `vendor/teams-engine/crates/calling/src/call/peer_sdp.rs`, `vendor/teams-engine/crates/calling/src/call/escalation.rs`, `vendor/teams-engine/crates/calling/src/call/commands.rs`, `vendor/teams-engine/vendor/webrtc-sys/src/rtp_sender.*`, `vendor/teams-engine/vendor/webrtc-sys/include/livekit/rtp_sender.h`, `vendor/teams-engine/vendor/libwebrtc/src/rtp_sender.rs`, `vendor/teams-engine/vendor/libwebrtc/src/native/rtp_sender.rs`, `vendor/teams-engine/crates/chatsvc/src/realtime/`, `vendor/teams-engine/crates/chatsvc/src/lib.rs`, `vendor/teams-engine/crates/session/src/error.rs`

**Status:** ready-for-agent

**Upstream commits:**

- `f119fa30` fix(calling): recover an established call after ICE failure (#222)
- `4f3d4027` fix(calling): pick the fastest Teams media relay automatically instead of hardcoding Europe (#316)
- `73a80c66` fix(calls): ask the encoder for key frames instead of a resolution nudge (#505)
- `c8cc7489` fix(calls): joining a meeting no longer stays on Joining when the callback socket died (#364)
- `ea9deb0b` fix(calls): the call connection's drops and reconnects show in the diagnostics log (#453)
- `0615e92f` fix(calls): hanging up closes the call window at once (#551)
- `112dac3a` fix(calls): a call asks for a new sign-in instead of blaming the connection (#1160)

- [ ] Teams Org **Provider**: an expired-**Session** error from the engine maps to the **Hub**'s existing sign-in request, not to a connection error; red test first at the Teams **Provider** seam if the mapping changes.
- [ ] Our hang-up and cancel behaviour (call-end-and-signaling: hang up always ends locally) stays green.
- [ ] Every upstream commit listed here is in the tree as one cherry-pick with paths under `vendor/teams-engine`, the upstream subject kept and an `Upstream: <sha>` trailer; its own tests run and pass in our tree (**Provider** seam: the `calling` / `session` / `chatsvc` crate tests).
- [ ] Each listed commit's ledger row says `taken`, `adapted` (what changed) or `skipped` (why).
- [ ] Our local engine behaviour stays green: ScreenViewer modalities, screen line stays one line, Personal signalling, ring and cancel, Transcript tap.
- [ ] `./scripts/quality-gate.sh` and `./scripts/check-agent-guardrails.sh` green.
