# 02: *Own voice* end to end: Call → whisper → Transcript at the Conversation

**What to build:** With the feature on and a ready model, the Call cockpit shows «Transkript». Choosing *Own voice* taps the microphone after the mic chain into a 16 kHz mono buffer in RAM (cap 4 h), shows «Transkript läuft», and never writes audio to disk. After the Call a background job runs whisper (via `whisper-rs`, CUDA feature where built) off the Hub tick and shows progress. The Transcript («Ich» segments with timestamps) is stored and shown at the Conversation of the Call, where it can be copied and deleted. Turning the feature off mid-Call drops the buffer and hides the control.

**Blocked by:** 01

**Status:** ready-for-agent

**Touches:** `vendor/teams-engine/crates/calling/src/software_audio.rs`, `crates/xbabel-core/src/contracts.rs`, `crates/xbabel-core/src/domain.rs`, new `crates/xbabel-app/src/controller/call_transcript.rs`, `crates/xbabel-app/src/ui_call_cockpit/dial.rs`, `crates/xbabel-transcribe/`, new `crates/xbabel-store/src/sqlite_transcripts.rs`, Conversation view in `crates/xbabel-app/src/ui_*.rs`, `crates/xbabel-app/src/main.rs` (net zero lines)

- [ ] `calling` engine test: the mic tap delivers 16 kHz mono samples after the mic chain and stops at the cap.
- [ ] `HubController` test with a stand-in transcriber: Call ends → job runs → Transcript with «Ich» segments is stored and listed at the Conversation; progress is visible while it runs.
- [ ] `HubController` test: switching the feature off mid-Call drops the buffer and no Transcript is written.
- [ ] `HubController` test: deleting a Transcript removes it from the store and the Conversation.
- [ ] `ui_call_cockpit/dial.rs` shows «Transkript» / «Transkript läuft» and the Conversation view offers copy and delete, both calling the controller; `main.rs` drives the job without growing.
- [ ] Manual check: a real Teams Call with the `large-v3-turbo` model gives readable German.
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.
