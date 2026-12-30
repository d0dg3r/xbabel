# 01: Small fixes for sign-in and calls

**Status:** ready-for-agent

**Touches:** vendor/teams-engine/crates/session, vendor/teams-engine/crates/calling, vendor/teams-engine/crates/chatsvc

## What to build

Short fixes with a clear gain and no new surface. `b27b664a` comes first: in a long **Call** WebRTC reports the same candidates again and again, our `Gathered` in `call/peer_sdp.rs` keeps them all, and upstream saw 1:1 screen share and hold fail after five minutes. It conflicts today; if it cannot stand without the rework, it moves to 03.

## Commits

- `b27b664a` fix(calls): keep 1:1 screen sharing and hold working after five minutes (#2179)
- `94111f1c` fix(sign-in): no second "sign in again" right after you signed in
- `1e0340c1` fix(calls): stop reporting a hangup failure when Teams already closed the call leg (#2180)
- `29241c45` fix(calls): a call change with an unnamed or bare video line is no longer rejected
- `62074be8` fix(calls): calls connect when security software blocks the network card and hides it
- `d020ebbc` fix(sync): live updates and incoming calls work behind a company proxy
- `bb650c68` perf(chat): one slow answer no longer holds up opening a channel (#1635)
- `b2acdf4c` fix(channels): a guest whom Conditional Access keeps from Graph sees the teams again
- `d5d8b998` feat(calls): the report of a call that does not connect says which ways it tried

## Acceptance criteria

- [ ] Every commit above is taken, adapted or skipped with a reason in the ledger
- [ ] Upstream tests that come with a commit are green in the `calling`, `session` and `chatsvc` crates
- [ ] Existing **Hub** and **Provider** tests stay green in the workspace run; where a commit and our own tests disagree, our tests win and the ledger says so
