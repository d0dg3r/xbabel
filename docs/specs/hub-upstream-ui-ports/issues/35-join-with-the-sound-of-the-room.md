# 35: Join with the sound of the room

**What to build:** In a room with its own meeting device, a user joins a Teams meeting without microphone and speaker of this computer, so that nothing echoes. See [spec](../spec.md). The owner said yes on 2026-12-31 ([ticket 31](31-owner-decisions-from-wave-3.md)).

**Blocked by:** None (can start immediately)

**Touches:** `crates/xbabel-core/src/domain.rs`, `crates/xbabel-teams/src/org_call`, `crates/xbabel-app/src/controller`, `crates/xbabel-app/src/ui_call_cockpit`

**Status:** done

**Upstream:** `c36d04f5`

- [x] **Hub**: joining a meeting offers «Ton des Raums». The choice holds for this **Call** only.
- [x] **Provider** seam: the **Call** then starts muted and plays nothing, also after a change of the devices.
- [x] **Call Cockpit**: it says that the sound comes from the room, and one press switches to the devices of this computer.

## Comments

- Upstream also finds the device of the room and calls it into the meeting. That is not part of this ticket.
- 2026-12-31: the offer is a second button beside «Beitreten», in the event details and in the Calls card for a pasted link. It shows only where a Teams work account joins as a **Call**. The mute button and the volume do nothing while the room has the sound; the line on the stage has the switch. After the switch the microphone is still muted.
- Muted and volume 0, not the engine's `DisableAudio`: there is no way back from that one in the same **Call**. Not checked in a real meeting.
