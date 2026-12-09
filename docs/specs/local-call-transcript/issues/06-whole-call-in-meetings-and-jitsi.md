# 06: *Whole call* in meetings and Jitsi

**What to build:** A newcomer without consent pauses remote capture and offers «Erneut anfragen» (never sent automatically). A no after a yes withdraws consent and stops remote capture. When the Provider reports no Participants, only *Own voice* is offered. A 👍 on the request counts where the Provider reports reactions. Remote segments carry the dominant speaker's name. The Jitsi MeetingChat carries the request.

**Blocked by:** 05

**Status:** ready-for-agent

**Touches:** `crates/xbabel-app/src/controller/call_transcript.rs`, `crates/xbabel-app/src/ui_call_cockpit/dial.rs`, `crates/xbabel-jitsi/src/provider.rs`, `crates/xbabel-app/src/controller/chats/jitsi_meeting_chat.rs`

- [ ] `HubController` test: a newcomer pauses remote capture until they agree; «Erneut anfragen» sends only on click.
- [ ] `HubController` test: «stopp» after «ja» withdraws consent and stops remote capture.
- [ ] `HubController` test: a Call without reported Participants offers only *Own voice*.
- [ ] `HubController` test: a 👍 reaction on the request counts as yes where reactions arrive.
- [ ] `HubController` test: remote segments are labelled from `CallParticipantMarks.dominant_speaker`.
- [ ] Jitsi Provider test: the request goes out through the MeetingChat.
- [ ] `ui_call_cockpit/dial.rs` shows the pause state and «Erneut anfragen», calling the controller.
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.
