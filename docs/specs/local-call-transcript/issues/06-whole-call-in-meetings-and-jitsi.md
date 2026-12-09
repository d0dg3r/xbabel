# 06: *Whole call* in meetings and Jitsi

**What to build:** A newcomer without consent pauses remote capture and offers «Erneut anfragen» (never sent automatically). A no after a yes withdraws consent and stops remote capture. When the Provider reports no Participants, only *Own voice* is offered. A 👍 on the request counts where the Provider reports reactions. Remote segments carry the dominant speaker's name. The Jitsi MeetingChat carries the request.

**Blocked by:** 05

**Status:** done

**Touches:** `crates/xbabel-app/src/controller/call_transcript.rs`, `crates/xbabel-app/src/ui_call_cockpit/dial.rs`, `crates/xbabel-jitsi/src/provider.rs`, `crates/xbabel-app/src/controller/chats/jitsi_meeting_chat.rs`

- [x] `HubController` test: a newcomer pauses remote capture until they agree; «Erneut anfragen» sends only on click.
- [x] `HubController` test: «stopp» after «ja» withdraws consent and stops remote capture.
- [x] `HubController` test: a Call without reported Participants offers only *Own voice*.
- [x] `HubController` test: a 👍 reaction on the request counts as yes where reactions arrive.
- [x] `HubController` test: remote segments are labelled from `CallParticipantMarks.dominant_speaker`.
- [x] Jitsi Provider test: the request goes out through the MeetingChat.
- [x] `ui_call_cockpit/dial.rs` shows the pause state and «Erneut anfragen», calling the controller.
- [x] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.

## Comments

- Seams: Hub tests in `controller/call_transcript/consent/meeting_tests.rs` drive a Jitsi meeting (fixture `jitsi_meeting`: a Jitsi `CallProvider` stand-in that records the **MeetingChat**, tiles through `CallEvent::Media`, replies through `CallEvent::MeetingChat`). A reply in the **MeetingChat** now reaches `note_transcript_consent_reply` from `on_jitsi_meeting_chat_line`; Jitsi gives no time, so `answered_epoch_secs` stays empty there.
- Newcomer: the **Hub** tick (`poll_call_transcripts`) adds a **Participant** who joined after the request as waiting, so the remote side pauses. Their replies count only after «Erneut anfragen» (`ask_transcript_consent_again`, the same request again, only on the click). The cockpit strip shows «Pausiert, bis zugestimmt hat: …» and the «Erneut anfragen» button (`press_ask_consent_again` in `ui_call_cockpit/dial.rs`). A waiting **Participant** who leaves again still holds the pause; not handled here.
- Withdrawal: «stopp» after «ja» already worked from 05; the meeting test pins it for several **Participant**s in a **MeetingChat**.
- No **Participant**s: the meeting test passed on its first run; 05 had already hidden «Ganzer Call» when the **Provider** reports no tiles. It pins that for Jitsi.
- 👍 reactions: **Teams Org** reports them. A `MessageUpdate` refetches the message, and `org_message.rs` turns its `emotions` into `MessagePart::Reaction { key, user_id }`. A `like` from a **Participant** on the request (matched by its whitespace-normalised text, since the local line id is not the server id) counts as consent with way «reaction» (`note_transcript_consent_reactions`). Other keys are no answer. Taking a 👍 back does not withdraw; only a «nein»/«stopp» reply does. **Jitsi** does not report message reactions: `chat.rs` drops a `groupchat` stanza without a body, and the XEP-0444 `<reactions>` element is not parsed. Jitsi meeting reactions (`CallEvent::Reactions`, «like») arrive, but they are not tied to the request message, so they do not count as consent.
- Dominant speaker: `CallAudioTap::position_ms` gives the capture clock; each `CallEvent::ParticipantMarks` change during *Whole call* records `(position, name)`. Remote segments take the speaker at their start, else «Gegenseite». `TranscriptSegment.speaker` is stored in a new `speaker` column (added by `ALTER TABLE` to an older store). Only Jitsi reports a dominant speaker today; Teams Org lines stay «Gegenseite».
- Jitsi Provider test `the_transcript_consent_request_goes_out_unchanged_as_one_meeting_chat_message` passed on its first run (the **MeetingChat** send from jitsi-native-call 08 already carried any text). It pins the bilingual two-line request.
- `main.rs`, `call_cockpit.rs`, `org_call.rs` unchanged.
- Review fix (`ticket/local-call-transcript-review`): the open newcomer item is closed. On the **Hub** tick a **Participant** who is still waiting and no longer among the tiles leaves the consent record, so the remote side resumes once everyone left has agreed; an agreed or refused answer stays in the record (`a_waiting_newcomer_who_leaves_again_resumes_the_remote_capture`). Also fixed: with one consent row, only a reply from that **Participant**, or a reply without a sender id, counts; another chat member's «ok» no longer starts the remote side (`another_chat_members_ok_does_not_start_the_remote_capture`).
