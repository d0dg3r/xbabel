# 03: EndMeeting reaches the engine

**What to build:** `CallCommand::EndMeeting` is sent to the engine as `EndMeeting` instead of being turned into a local hangup, and local **Call** state is cleared as for a hangup (audit A17). See [spec](../spec.md).

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-teams/src/org_call.rs`, `crates/xbabel-teams/tests/org_call.rs`

**Status:** ready-for-agent

- [ ] `xbabel-teams` `TeamsOrgLiveCallProvider`: dispatching `EndMeeting` sends `CallCommand::EndMeeting` to the bridge (not `Hangup`) and reports the **Call** ended.
- [ ] `xbabel-teams` `TeamsOrgLibraryCall`: dispatching `EndMeeting` records `EndMeeting` on the transport and ends the **Call**.
