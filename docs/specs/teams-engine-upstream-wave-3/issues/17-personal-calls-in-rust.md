# 17: Personal 1:1 Calls through the engine

**Status:** ready-for-agent

**Blocked by:** 07

**Touches:** vendor/teams-engine/crates/calling, vendor/teams-engine/crates/chatsvc/src/realtime, crates/xbabel-teams/src/personal_call.rs

## What to build

Teams Free **Call**s run in Rust like the ones of a work **Account**: the engine sends the invitation, carries the sound and shares the screen. Today the windowless page places and owns the **Call**.

This replaces the decision «Rust posts no `cpconv`» of [teams-personal-1to1-ring](../../teams-personal-1to1-ring/spec.md) ticket 04 (owner, 2026-12-30). That decision came from an invitation built by hand, without SDP, endpoint and callback links, which Teams answered with `400`. The engine builds the whole invitation.

## Commits

- `97ef1e60` fix(calling): enable 1:1 calls and screen sharing on personal Teams Free accounts (#1395)
- `01734378` feat(personal): add the read-receipt gate so already-read chats stay quiet (#303): only the live connection of a personal **Account**, which `97ef1e60` builds on

## Acceptance criteria

- [ ] Every commit above is taken, adapted or skipped with a reason in the ledger
- [ ] SkypeToken, bearer and TURN password stay out of logs and files; the page fetch list grows only by the calling hosts, by path
- [ ] Red first at the **Provider**: placing a personal 1:1 **Call** goes to the engine with the **Conversation** and the callee, answering and declining a ring too
- [ ] Mute, camera, screen share and hang-up of a personal **Call** use the same engine commands as a work **Call**
- [ ] A ring is shown once, although page and engine both hear it
- [ ] The page path stays as a fallback until a live personal **Call** has worked both ways; then it goes, with its tests
- [ ] The older spec and `GLOSSARY.md` say the new way
