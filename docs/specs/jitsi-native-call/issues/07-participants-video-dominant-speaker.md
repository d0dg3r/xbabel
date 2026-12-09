# 07: Participants, remote video and the dominant speaker

**What to build:** During a Jitsi **Call** the cockpit lists the **Participant**s from the meeting with display name, mute and camera state, live as they join and leave. It shows their cameras in the video tiles and marks the dominant speaker. The dominant-speaker marker is new for the **Hub**: it is one optional **Participant** marker on the **Call** that any **Provider** may fill; until one does, nothing changes for Teams and SIP.

**Blocked by:** 02

**Touches:** `crates/xbabel-jitsi/`, `crates/xbabel-core/src/domain.rs`, `crates/xbabel-app/src/controller/call_cockpit.rs`, `crates/xbabel-app/src/controller/chats/call_media.rs`, `crates/xbabel-app/src/ui_call_cockpit/media.rs`

**Status:** done

- [x] **Provider** `xbabel-jitsi`: MUC presence (nick, `SourceInfo`) yields **Participant** join, leave, mute and camera events; the bridge `DominantSpeakerEndpointChangeEvent` yields the dominant speaker; remote video tracks are reported as `CallMediaSurface` tiles keyed by **Participant**.
- [x] **Provider** `xbabel-jitsi`: our presence carries `jitsi_participant_codecList` (VP8 first), and the bridge channel sends `ReceiverVideoConstraints` for the tile size.
- [x] **Hub**: `active_call_participants` for a Jitsi **Call** returns the meeting's **Participant**s with name, mute and camera state, and the dominant speaker marked; it updates on join and leave.
- [x] **Hub**: Teams and SIP **Call**s show no dominant speaker and keep their current **Participant** rows.
- [x] `ui_call_cockpit/media.rs` renders the remote tiles and the dominant-speaker marker the **Hub** returned.
- [x] The `#[ignore]` live test asserts that a browser **Participant**'s video decodes.

**Note:** `active_call_participants` keeps returning plain **Participant**s (names, join and leave). Mute, camera and the dominant speaker come with them from `active_call_participant_rows`, fed by the new `CallEvent::ParticipantMarks`; `CallTile` and `CallMediaSurface` stay unchanged so no frozen file grows.

## Comments

- Review fix: `CallState::Ended` clears the **Participant** markers only when the ending **Account** reported them; a Teams end keeps the Jitsi markers (`a_teams_call_that_ends_keeps_the_live_jitsi_calls_markers`).
