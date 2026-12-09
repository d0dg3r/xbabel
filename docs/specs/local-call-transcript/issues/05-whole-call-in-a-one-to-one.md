# 05: *Whole call* in a 1:1 with TranscriptConsent

**What to build:** In a 1:1 Call, *Whole call* shows a preview of the bilingual consent request and sends it to the Conversation only on the user's click (draft-only, ADR-0013). Replies after the request are matched against the yes and no word lists; anything else does not count. A manual «mündlich» mark records spoken consent. A chip per Participant shows the state. The remote side is captured only after a yes; until then the fallback to *Own voice* applies. Segments are «Ich» and «Gegenseite», and the TranscriptConsent record is stored with the Transcript.

**Blocked by:** 02

**Status:** done

**Touches:** `vendor/teams-engine/crates/calling/src/transcript_tap.rs`, `vendor/teams-engine/crates/calling/src/call/signaling_loop.rs`, `crates/xbabel-teams/src/transcript_tap.rs`, `crates/xbabel-core/src/domain.rs`, `crates/xbabel-app/src/controller/call_transcript.rs`, new `crates/xbabel-app/src/controller/call_transcript/consent.rs`, `crates/xbabel-app/src/controller/chats/conversation_actions.rs`, `crates/xbabel-app/src/ui_call_cockpit/dial.rs`, `crates/xbabel-store/src/sqlite_transcripts.rs`

- [x] `calling` engine test: the remote tap delivers 16 kHz mono samples on the same clock as the mic tap.
- [x] `HubController` test: the request is sent only after the click; nothing is sent automatically.
- [x] `HubController` test: «ja» after the request starts remote capture; «nein» or an unrelated reply does not; a reply before the request is ignored.
- [x] `HubController` test: the «mündlich» mark counts as consent and is stored as such.
- [x] `HubController` test: the stored Transcript has «Ich» and «Gegenseite» segments and the TranscriptConsent record.
- [x] `ui_call_cockpit/dial.rs` shows the preview, the send button, the chips and the «mündlich» mark, calling the controller.
- [x] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.

## Comments

- Seams: `calling::transcript_tap` (`the_remote_tap_delivers_16_khz_on_the_microphone_clock`: `push_following` fills a late or gappy remote side with silence up to the microphone tap, so both sides share one clock; `feed_remote_tap` copies the remote audio track from `signaling_loop.rs`, a newer track ends the older feed). The remote side is fed from the remote track itself rather than `software_audio.rs`, because the default device-track path has no software feeder. `org_call.rs` (frozen) was not needed: the remote tap sits in `xbabel-teams/src/transcript_tap.rs` (`EngineRemoteTap`).
- Hub: `controller/call_transcript/consent.rs` with tests in `consent/tests.rs` (stand-in taps and `SampleEcho` transcriber, Teams Org 1:1 fixture `one_to_one` with Ada's **Call** tile). Replies arrive through `apply_org_realtime_message` (`note_transcript_consent_reply`); only lines after the request, whole-word and case-insensitive, count; a no after a yes withdraws and stops the remote side. «mündlich» takes the click time from `ui_call_cockpit/dial.rs` (no wall-clock read in the controller).
- Cockpit: `press_whole_call_transcript`, `press_send_consent_request`, `press_spoken_consent` in `ui_call_cockpit/dial.rs`, strip `render_transcript_consent_strip` under the toolbar. `main.rs` unchanged.
- Left for later tickets: reactions (👍 on the request), newcomer pause and «Erneut anfragen» (06), the request language setting and the fallback switch (07). The request names the **Account** display name, as the spec text says.
