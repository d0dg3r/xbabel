# 13: Merge two calls into one

**Status:** ready-for-agent

**Blocked by:** 03, 04

**Touches:** vendor/teams-engine/crates/calling, crates/xbabel-app

## What to build

A held **Call** and the active one become one.

## Commits

- `9deaf550` feat(calls): merge two calls into one

## Acceptance criteria

- [ ] The engine part is taken or adapted, with its tests
- [ ] `HubController` merges the held and the active **Call**, and keeps both when Teams refuses
- [ ] The control in the **Call Cockpit**: `ui_*.rs` and `main.rs` call this method
