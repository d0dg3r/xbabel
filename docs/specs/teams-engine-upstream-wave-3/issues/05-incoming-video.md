# 05: Incoming video

**Status:** done

**Blocked by:** 02

**Touches:** vendor/teams-engine/crates/calling/src/video_receive.rs, vendor/teams-engine/crates/calling/src/video_layout.rs

## What to build

No dropped frames on jitter, and video in the size of the tile.

## Commits

- `daaefab4` perf(calls): video keeps every frame through jitter and redraws the call window less
- `0810a07a` perf(calls): ask the mixer for video the size of each tile (#609)
- `e2ef8a9d` feat(calling): show live video/screenshare resolution, fps, and bitrate in Call health (#1480)
- `f567a97c` perf(calling): convert and scale incoming YUV video on the GPU (#1832)
- `237a12d8` feat(calls): the call report names people whose picture does not arrive (needs `0810a07a`)
- `c360d20b` fix: answers to open review comments on merged pull requests

## Acceptance criteria

- [x] Every commit above is taken, adapted or skipped with a reason in the ledger
- [x] Upstream tests that come with a commit are green in the `calling`, `session` and `chatsvc` crates
- [x] Existing **Hub** and **Provider** tests stay green in the workspace run; where a commit and our own tests disagree, our tests win and the ledger says so

## Notes

- `f567a97c` is skipped: converting on the graphics card needs a changed copy of GPUI, and we carry none. Taking it means maintaining such a copy, a decision for the owner.
- The engine answers tile sizes, but the **Hub** never sends any, so every person keeps the size chosen by order. Sending them is in ticket 10, and so is showing the size and rate of our own picture.
- Not checked: a live **Call**.
