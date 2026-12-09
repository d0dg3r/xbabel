# 05: *Whole call* in a 1:1 with TranscriptConsent

**What to build:** In a 1:1 Call, *Whole call* shows a preview of the bilingual consent request and sends it to the Conversation only on the user's click (draft-only, ADR-0013). Replies after the request are matched against the yes and no word lists; anything else does not count. A manual «mündlich» mark records spoken consent. A chip per Participant shows the state. The remote side is captured only after a yes; until then the fallback to *Own voice* applies. Segments are «Ich» and «Gegenseite», and the TranscriptConsent record is stored with the Transcript.

**Blocked by:** 02

**Status:** ready-for-agent

**Touches:** `vendor/teams-engine/crates/calling/src/software_audio.rs`, `crates/xbabel-app/src/controller/call_transcript.rs`, `crates/xbabel-app/src/ui_call_cockpit/dial.rs`, `crates/xbabel-teams/src/org_call.rs`, `crates/xbabel-store/src/sqlite_transcripts.rs`

- [ ] `calling` engine test: the remote tap delivers 16 kHz mono samples on the same clock as the mic tap.
- [ ] `HubController` test: the request is sent only after the click; nothing is sent automatically.
- [ ] `HubController` test: «ja» after the request starts remote capture; «nein» or an unrelated reply does not; a reply before the request is ignored.
- [ ] `HubController` test: the «mündlich» mark counts as consent and is stored as such.
- [ ] `HubController` test: the stored Transcript has «Ich» and «Gegenseite» segments and the TranscriptConsent record.
- [ ] `ui_call_cockpit/dial.rs` shows the preview, the send button, the chips and the «mündlich» mark, calling the controller.
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.
