# 09: Windows and macOS sound, diagnostics, tests

**Status:** ready-for-agent

**Blocked by:** 02

**Touches:** vendor/teams-engine/crates/calling, vendor/teams-engine/crates/session

## What to build

Not built on our machines: taken when they apply without risk for Linux, otherwise skipped with a reason.

## Commits

- `d3297a21` fix(calls): calls have sound on Windows when the speaker runs at 192 kHz or in surround (#1512)
- `28bc7cc0` feat(calls): the call report shows how full the voices sound
- `b6f11935` feat(calls): save received sound for diagnostics in every call (#1871)
- `c757d8fd` test(calling): score recordings of a call from 1 to 5 as listeners would (#1879)
- `fae8987b` test(calling): compare what a call sends with what Teams web sends
- `7c2d0a3c` test(chatsvc): compare what we write with what Teams web sends
- `579df5ac` test(calls): the recording notice tests survive a slow test machine
- `97a8d833` test(calls): the call recovery tests pass under WSL with mirrored networking
- `310ae1dd` chore(session): the request line in the log names drafts, receipts, Conversations and conversations apart
- `b3865ca7` chore(diagnostics): the request log names settings, read marks and post metadata
- `e9ba6221` refactor(diagnostics): each account logs to its own folder

## Acceptance criteria

- [ ] Every commit above is taken, adapted or skipped with a reason in the ledger
- [ ] Upstream tests that come with a commit are green in the `calling`, `session` and `chatsvc` crates
- [ ] Existing **Hub** and **Provider** tests stay green in the workspace run; where a commit and our own tests disagree, our tests win and the ledger says so
