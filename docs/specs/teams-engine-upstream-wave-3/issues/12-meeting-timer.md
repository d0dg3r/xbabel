# 12: Meeting timer

**Status:** ready-for-agent

**Blocked by:** 04

**Touches:** vendor/teams-engine/crates/calling, crates/xbabel-app

## What to build

See and start the shared countdown of a meeting.

## Commits

- `0a3d0cc6` feat(calls): add a shared countdown timer to meetings (#1677)
- `2d1cc758` fix(calls): the meeting timer can be cancelled after a change was refused
- `2cbf580a` fix(calls): a meeting timer started in Teams counts down

## Acceptance criteria

- [ ] The engine part is taken or adapted, with its tests
- [ ] `HubController` shows a running timer, starts and cancels one
- [ ] The timer in the **Call Cockpit**: `ui_*.rs` and `main.rs` call these methods
