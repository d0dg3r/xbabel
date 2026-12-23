# 02: Teams Sessions and the MeetingStage start on the pipe

**What to build:** The Teams **Session** and **MeetingStage** Chromium commands use `--remote-debugging-pipe` and a `DevtoolsId` in place of a picked port. See [spec](../spec.md).

**Blocked by:** 01

**Touches:** `crates/xbabel-teams/src/session.rs`, `crates/xbabel-teams/src/session/start.rs`, `crates/xbabel-stage/src/chromium.rs`

**Status:** done

- [x] `xbabel-teams` `teams_chromium_command`: carries `--remote-debugging-pipe`, names its `DevtoolsId`, and has no `--remote-debugging-port`.
- [x] `xbabel-stage` **MeetingStage** command: the same.

## Comments

- 2026-12-14: `ProcessCommand.devtools` names the pipe; `OsProcessSpawner` registers it and unregisters on stop. RED: the **MeetingStage** command test and two `session_start` asserts. The TCP mock servers in `chat_cdp`, `dual_session` and `cdp_stage` became a stand-in browser on the pipe (`tests/support/stand_in_browser.rs`).
