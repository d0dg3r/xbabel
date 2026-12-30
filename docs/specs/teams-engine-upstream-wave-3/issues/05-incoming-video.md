# 05: Incoming video

**Status:** ready-for-agent

**Blocked by:** 02

**Touches:** vendor/teams-engine/crates/calling/src/video_receive.rs, vendor/teams-engine/crates/calling/src/video_layout.rs

## What to build

No dropped frames on jitter, video in the size of the tile, conversion on the graphics card. The two GPU tests run only when the owner is at the machine.

## Commits

- `daaefab4` perf(calls): video keeps every frame through jitter and redraws the call window less
- `0810a07a` perf(calls): ask the mixer for video the size of each tile (#609)
- `e2ef8a9d` feat(calling): show live video/screenshare resolution, fps, and bitrate in Call health (#1480)
- `f567a97c` perf(calling): convert and scale incoming YUV video on the GPU (#1832)
- `237a12d8` feat(calls): the call report names people whose picture does not arrive (needs `0810a07a`)
- `c360d20b` fix: answers to open review comments on merged pull requests

## Acceptance criteria

- [ ] Every commit above is taken, adapted or skipped with a reason in the ledger
- [ ] Upstream tests that come with a commit are green in the `calling`, `session` and `chatsvc` crates
- [ ] Existing **Hub** and **Provider** tests stay green in the workspace run; where a commit and our own tests disagree, our tests win and the ledger says so
