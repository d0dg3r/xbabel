# 17: Personal 1:1 Calls through the engine

**Status:** done

**Blocked by:** 07

**Touches:** vendor/teams-engine/crates/calling, vendor/teams-engine/crates/chatsvc/src/realtime, crates/xbabel-teams/src/personal_call.rs

## What to build

Teams Free **Call**s run in Rust like the ones of a work **Account**: the engine sends the invitation, carries the sound and shares the screen. Today the windowless page places and owns the **Call**.

This replaces the decision «Rust posts no `cpconv`» of [teams-personal-1to1-ring](../../teams-personal-1to1-ring/spec.md) ticket 04 (owner, 2026-12-30). That decision came from an invitation built by hand, without SDP, endpoint and callback links, which Teams answered with `400`. The engine builds the whole invitation.

## Commits

- `97ef1e60` fix(calling): enable 1:1 calls and screen sharing on personal Teams Free accounts (#1395)
- `01734378` feat(personal): add the read-receipt gate so already-read chats stay quiet (#303): only the live connection of a personal **Account**, which `97ef1e60` builds on

## Acceptance criteria

- [x] Every commit above is taken, adapted or skipped with a reason in the ledger
- [x] SkypeToken, bearer and TURN password stay out of logs and files; the page fetch list grows only by the calling hosts, by path
- [x] Red first at the **Provider**: placing a personal 1:1 **Call** goes to the engine with the **Conversation** and the callee, answering and declining a ring too
- [x] Mute, camera, screen share and hang-up of a personal **Call** use the same engine commands as a work **Call**
- [x] A ring is shown once, although page and engine both hear it
- [x] The page path stays as a fallback until a live personal **Call** has worked both ways; then it goes, with its tests
- [x] The older spec and `GLOSSARY.md` say the new way

## Notes

- The page keeps the **Call**s until the engine of the **Account** runs, and when it does not start. The engine is tried four times; a failure goes to the diagnostics, not to the **Hub**.
- During a page **Call** nothing is swapped. The engine takes over when that **Call** has ended, and what it hears until then is not shown.
- Our own MRI comes from the chat list. A new **Account** without a chat stays with the page until one names it.
- SDP and the TURN grant are now in the memory of the **Hub**, as for Teams Org. SkypeToken and bearers stay in the page.
- An incoming ring still sounds from the page. For a **Call** the engine placed, the **Hub** plays the ringback.
- A callee we know only by a bare GUID is addressed as a work **Account**.
- Not checked live: ticket 16. Until then the page path and its tests stay.
