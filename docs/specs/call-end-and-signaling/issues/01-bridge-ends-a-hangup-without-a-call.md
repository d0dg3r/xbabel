# 01: The bridge ends a hangup without an active Call

**What to build:** When the Teams Org bridge gets `Hangup` or `EndMeeting` and holds no active **Call**, it sends `CallEvent::State(CallState::Ended)` instead of dropping the command (audit A9a). See [spec](../spec.md).

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-teams/src/org_call.rs`, `crates/xbabel-teams/tests/org_call.rs`

**Status:** done

- [x] `xbabel-teams` bridge: `Hangup` with no active **Call** sends one `CallEvent::State(CallState::Ended)`.
- [x] `xbabel-teams` bridge: `EndMeeting` with no active **Call** sends one `CallEvent::State(CallState::Ended)`.
- [x] `xbabel-teams` bridge: other commands with no active **Call** still send nothing.

## Comments

Done. `spawn_org_call_bridge` sends `State(Ended)` for `Hangup`/`EndMeeting` with no active **Call**. Tests in `crates/xbabel-teams/tests/org_call_end.rs` (RED on the old bridge: empty event list). Device mappers moved to `org_call/devices.rs` so the frozen `org_call.rs` shrinks (ceiling 1525).
