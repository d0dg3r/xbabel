# 02: Screen share: the rework everything else builds on

**Status:** ready-for-agent

**Blocked by:** 01

**Touches:** vendor/teams-engine/crates/calling/src/share*, vendor/teams-engine/crates/calling/src/call

## What to build

The largest step (about 11000 lines). Most later call commits conflict only because this one is missing. `83a61677` was skipped for the same reason and gets a new verdict. A share that takes over from another presenter asks first; until the **Hub** has that question, the engine keeps today's behaviour.

## Commits

- `6192eade` fix(calling): retire direct 1:1 share lines cleanly when stopping a screen share (#1123)
- `48278eca` feat(calls): screen sharing takes over cleanly and asks before replacing another presenter (#1551)
- `910f38c9` fix(calls): a screen share that shows nothing ends with a notice (#1564)
- `24cda2e7` fix(calls): a screen shared from Windows stays sharp and does not stall while you scroll
- `651a5e57` feat(calls): a video you share plays smoothly for the others, at 30 frames per second
- `83a61677` fix(calling): restore camera changes after a rejected share stop (#793)
- `eaaa3573` fix(calls): sharing your screen with computer sound works on macOS (#1515)
- `01cffd17` fix(calls): a screen that Windows shows nothing of is captured another way
- `ff579230` feat(calls): the share panel looks and works like in Teams
- `ecf2d0bd` fix(calls): prevent Windows crash when holding or ending a screen share (#2176)

## Acceptance criteria

- [ ] Every commit above is taken, adapted or skipped with a reason in the ledger
- [ ] Upstream tests that come with a commit are green in the `calling`, `session` and `chatsvc` crates
- [ ] Existing **Hub** and **Provider** tests stay green in the workspace run; where a commit and our own tests disagree, our tests win and the ledger says so
