# 14: Breakout rooms and meeting options

**Status:** ready-for-agent

**Blocked by:** 04

**Touches:** vendor/teams-engine/crates/calling, vendor/teams-engine/crates/chatsvc, crates/xbabel-app

## What to build

The organizer creates, fills, opens and closes rooms, and changes meeting options. The largest new surface, so it comes last; a prototype decides where it lives.

## Commits

- `7c620c23` feat(calls): the organizer creates, fills, opens and closes breakout rooms
- `ad94f93d` feat(calendar): meeting options of an own meeting, without joining it
- `038fc75d` feat(calendar): pick the Teams meeting options while creating a meeting (#1844)
- `dcb306b5` feat(calls): more meeting options, such as who can admit from the lobby
- `2ebadc1c` feat(calendar): see the sensitivity label of a meeting, and choose it in the meeting options
- `8cdbd621` feat(calendar): give a new meeting a sensitivity label
- `2e5f61c1` feat(meetings): choose co-organizers in the meeting options

## Acceptance criteria

- [ ] The engine part is taken or adapted, with its tests
- [ ] `HubController` creates, fills, opens and closes rooms as organizer
- [ ] `HubController` reads and changes meeting options of an own meeting
- [ ] The surface chosen from the prototype: `ui_*.rs` and `main.rs` call these methods
