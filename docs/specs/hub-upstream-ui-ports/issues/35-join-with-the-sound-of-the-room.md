# 35: Join with the sound of the room

**What to build:** In a room with its own meeting device, a user joins a Teams meeting without microphone and speaker of this computer, so that nothing echoes. See [spec](../spec.md). The owner said yes on 2026-12-31 ([ticket 31](31-owner-decisions-from-wave-3.md)).

**Blocked by:** None (can start immediately)

**Touches:** `crates/xbabel-core/src/domain.rs`, `crates/xbabel-teams/src/org_call`, `crates/xbabel-app/src/controller`, `crates/xbabel-app/src/ui_call_cockpit`

**Status:** ready-for-agent

**Upstream:** `c36d04f5`

- [ ] **Hub**: joining a meeting offers «Ton des Raums». The choice holds for this **Call** only.
- [ ] **Provider** seam: the **Call** then starts muted and plays nothing, also after a change of the devices.
- [ ] **Call Cockpit**: it says that the sound comes from the room, and one press switches to the devices of this computer.

## Comments

- Upstream also finds the device of the room and calls it into the meeting. That is not part of this ticket.
