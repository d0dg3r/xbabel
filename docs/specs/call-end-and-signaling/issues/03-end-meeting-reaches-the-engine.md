# 03: EndMeeting reaches the engine

**What to build:** `CallCommand::EndMeeting` is sent to the engine as `EndMeeting` instead of being turned into a local hangup, and local **Call** state is cleared as for a hangup (audit A17). See [spec](../spec.md).

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-teams/src/org_call.rs`, `crates/xbabel-teams/tests/org_call.rs`

**Status:** done

- [x] `xbabel-teams` `TeamsOrgLiveCallProvider`: dispatching `EndMeeting` sends `CallCommand::EndMeeting` to the bridge (not `Hangup`) and reports the **Call** ended.
- [x] `xbabel-teams` `TeamsOrgLiveCallProvider`: dispatching `Hangup` still sends `CallCommand::Hangup`.

The page-bridge `TeamsOrgLibraryCall` has no end-for-all signalling on its transport; it keeps treating `EndMeeting` as a hangup.

## Comments

Done. `TeamsOrgLiveCallProvider` sends `CallCommand::EndMeeting` and clears local state through the shared `end_locally`. Tests in `crates/xbabel-teams/tests/org_call_end.rs` (RED: the old provider sent `Hangup`).
