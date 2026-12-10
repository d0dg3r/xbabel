# 04: Place an outgoing Personal Call on the page

**What to build:** Bug from a live check on 2026-12-10 (see ticket 03, last comment). **Anrufen** on a Teams Personal 1:1 posts a hand-built `cpconv` invitation from Rust. That body has no SDP blob, no endpoint and no callback links, and flightproxy answers `400 Bad Request` on every attempt. No placed Personal **Call** has ever reached Teams that way. The decision, approved by the user on 2026-12-10, is that **Anrufen** places the **Call** on the windowless Personal page itself: it opens the **Conversation** there and presses the page's own call button, the same way **Annehmen** presses the page's Accept (ticket 02). Then the page owns the **Call**. It builds the real invitation and plays the ringback, and its controls show dialing, connected and the end.

Live probe on 2026-12-10 00:41–00:42. The probe pressed the button by script on the user's Personal page, with an `8:live` callee on a phone, and read the page's labels every 400 ms:

| Phase | What the page shows |
| :--- | :--- |
| Idle, **Conversation** open | `button[data-tid="chat-call-audio-button"]` (`aria-label` «Audio call»), `chat-call-video-button` («Video call»); the open **Conversation** has an element with id `chat-header-<19: id>` |
| **Conversation** in the list | a treeitem whose `data-fui-tree-item-value` ends with `|<19: id>` |
| Dialing and ringing (about 1 s after the press) | `Leave`, `Mute mic`, and `[data-tid="call-status"]` («Calling …»); the page plays the ringback itself (PipeWire `Chromium \| Playback` on the default speaker, and the user heard it) |
| Connected (the callee answered) | `call-status` is gone, `[data-tid="roster-button-tile"]` appears, `Leave` stays, a status line «… joined the call» |
| Ended (the callee hung up) | `Leave` is gone and `chat-call-audio-button` is back; the page plays a short end sound |

The phone rang, and the user heard the ringback, answered, and hung up on the phone. In this window the **Hub** played no ringback, because it knew nothing of the **Call**.

**Blocked by:** None (builds on 03 B, which it partly replaces)

**Touches:** `crates/xbabel-teams/src/personal_call.rs`, `crates/xbabel-teams/src/personal_call/page_reads.rs`, `crates/xbabel-app/src/controller/call_sounds.rs`, `crates/xbabel-app/src/controller/chats/tests/personal_call_rings.rs`, `crates/xbabel-app/src/controller/call_sounds/tests/personal_tones.rs`, `crates/xbabel-teams/tests/personal_live_signalling.rs`, `docs/specs/call-tones/` (spec and ticket 04)

**Status:** ready-for-agent

- [ ] Provider: `place` (audio) runs a page script that opens the **Conversation** on the page if its `chat-header-<id>` is not shown (it clicks the list treeitem for that id), waits there for the call button, and presses `chat-call-audio-button`. A video place presses `chat-call-video-button`. It posts no `cpconv` and fetches no TURN grant. If the **Conversation** is not in the page's list, or the button does not appear, `place` fails with a plain error and the **Hub** shows it (no **MeetingStage**, story 9).
- [ ] Provider: the page controls read distinguishes dialing from in-call. `Leave` or Hang up together with `call-status` is dialing; `Leave` or Hang up without `call-status` is in-call. A placed **Call** reports `remote_connected` once the page shows in-call after dialing, and the **Hub** shows Connected without opening a window (as ticket 02 does for an answered **Call**).
- [ ] Hub: a placed Personal **Call** whose page controls go from dialing or in-call to gone ends in the **Hub** on that tick: the callee hung up, declined, or did not answer.
- [ ] Hub: hanging up a placed Personal **Call** presses `Leave` on the page and posts no `conv/…/leave`. The placed-call links from ticket 03 (B) are removed, together with code they leave unused.
- [ ] Call tones: the page plays the ringback of a placed Personal **Call**, so `HubController` asks for no sound while a Teams Personal **Call** rings in either direction. This is the decision the user approved first (call-tones ticket 04, comment 2026-12-09). Busy tone and end tone stay as they are now. Update the call-tones spec and its ticket 04 to match.
- [ ] Spec `teams-personal-1to1-ring`: the decisions «Outgoing invitation» and «Hang-up» and the open follow-up on outgoing Connected describe the page-placed **Call**.
- [ ] **Manual:** A person presses **Anrufen** in xbabel on the Personal 1:1 with the phone account. The phone rings, the ringback plays once (from the page, with no `pw-cat` stream), the **Hub** shows Connected when the phone answers, and both sides hear each other. Hanging up in xbabel before the answer stops the phone ringing. Hanging up on the phone ends the **Call** in the **Hub**. The result is noted under `## Comments`.

## Comments
