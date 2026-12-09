# 02: *Own voice* end to end: Call → whisper → Transcript at the Conversation

**What to build:** With the feature on and a ready model, the Call cockpit shows «Transkript». Choosing *Own voice* taps the microphone after the mic chain into a 16 kHz mono buffer in RAM (cap 4 h), shows «Transkript läuft», and never writes audio to disk. After the Call a background job runs whisper (via `whisper-rs`, CUDA feature where built) off the Hub tick and shows progress. The Transcript («Ich» segments with timestamps) is stored and shown at the Conversation of the Call, where it can be copied and deleted. Turning the feature off mid-Call drops the buffer and hides the control.

**Blocked by:** 01

**Status:** done

**Touches:** `vendor/teams-engine/crates/calling/src/software_audio.rs`, `crates/xbabel-core/src/contracts.rs`, `crates/xbabel-core/src/domain.rs`, new `crates/xbabel-app/src/controller/call_transcript.rs`, `crates/xbabel-app/src/ui_call_cockpit/dial.rs`, `crates/xbabel-transcribe/`, new `crates/xbabel-store/src/sqlite_transcripts.rs`, Conversation view in `crates/xbabel-app/src/ui_*.rs`, `crates/xbabel-app/src/main.rs` (net zero lines)

- [x] `calling` engine test: the mic tap delivers 16 kHz mono samples after the mic chain and stops at the cap.
- [x] `HubController` test with a stand-in transcriber: Call ends → job runs → Transcript with «Ich» segments is stored and listed at the Conversation; progress is visible while it runs.
- [x] `HubController` test: switching the feature off mid-Call drops the buffer and no Transcript is written.
- [x] `HubController` test: deleting a Transcript removes it from the store and the Conversation.
- [x] `ui_call_cockpit/dial.rs` shows «Transkript» / «Transkript läuft» and the Conversation view offers copy and delete, both calling the controller; `main.rs` drives the job without growing.
- [ ] Manual check: a real Teams Call with the `large-v3-turbo` model gives readable German.
- [x] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.

## Comments

- Manual check pending (user): a real Teams Call with the `large-v3-turbo` model.
- Seams: `calling::transcript_tap` (`a_full_tap_stops_at_its_cap`, plus the device-track hook test in `noise_stage.rs`); `controller/call_transcript/tests.rs` with a stand-in tap and transcriber; `press_call_transcript` in `ui_call_cockpit/dial.rs`; `transcript_clipboard_text` / `delete_transcript_card` in `ui_calendar/call_transcripts.rs`. The **Transcript**s show above the messages of the open **Conversation**. `main.rs` is unchanged; `hub_tick.rs` polls the speech run each tick; the speech run itself stays off the Hub tick.
