# 03: Hold, and calls longer than five minutes

**Status:** ready-for-agent

**Blocked by:** 02

**Touches:** vendor/teams-engine/crates/calling/src/hold.rs, vendor/teams-engine/crates/calling/src/candidates.rs, vendor/teams-engine/crates/calling/src/sdp.rs

## What to build

1:1 **Call**s keep screen share, 1080p and hold. `858d239e` was skipped and gets a new verdict.

## Commits

- `252f1747` fix(calls): a call is no longer shown as held after Resume, and a failed hold ends the consultation (#1602)
- `858d239e` fix(calls): a 1:1 call shows "On hold" with the click, and a waiting hold can be taken back (#1571)
- `733b4363` fix(calls): Hold pressed before the other side has connected is kept
- `dc9393a6` feat(calls): hold the active call when starting or answering another (#1715)
- `aea6d233` fix(calls): starting a call and its commands need far less stack
- `0be14989` fix(calls): keep 1:1 screen sharing, 1080p receive and hold working (#2178)

## Acceptance criteria

- [ ] Every commit above is taken, adapted or skipped with a reason in the ledger
- [ ] Upstream tests that come with a commit are green in the `calling`, `session` and `chatsvc` crates
- [ ] Existing **Hub** and **Provider** tests stay green in the workspace run; where a commit and our own tests disagree, our tests win and the ledger says so
