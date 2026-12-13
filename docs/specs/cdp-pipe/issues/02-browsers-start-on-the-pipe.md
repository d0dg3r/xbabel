# 02: Teams Sessions and the MeetingStage start on the pipe

**What to build:** The Teams **Session** and **MeetingStage** Chromium commands use `--remote-debugging-pipe` and a `DevtoolsId` in place of a picked port. See [spec](../spec.md).

**Blocked by:** 01

**Touches:** `crates/xbabel-teams/src/session.rs`, `crates/xbabel-teams/src/session/start.rs`, `crates/xbabel-stage/src/chromium.rs`

**Status:** ready-for-agent

- [ ] `xbabel-teams` `teams_chromium_command`: carries `--remote-debugging-pipe`, names its `DevtoolsId`, and has no `--remote-debugging-port`.
- [ ] `xbabel-stage` **MeetingStage** command: the same.

## Comments
