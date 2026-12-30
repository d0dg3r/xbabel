# 18: Late fixes from upstream

**Status:** done

**Blocked by:** 05, 08, 17

**Touches:** vendor/teams-engine/crates/calling, vendor/teams-engine/crates/chatsvc, vendor/teams-engine/vendor/webrtc-sys

## What to build

Five commits that landed after `fd078172` and repair faults our users can meet. They are taken ahead of the next wave (owner, 2026-12-30).

## Commits

- `c80e8cfa` fix(calls): no crash when a sound card has a long name (#2212)
- `32e0ce1f` fix(chat): files from some OneDrive accounts download again on a personal account (#1939)
- `acf7cc32` perf(calls): camera backgrounds need less processor time (#2244)
- `fe7185f1` fix(chat): a message you forwarded with a comment can be edited
- `b4a0bfa0` fix(calls): a PowerPoint Live deck somebody presents shows in the meeting (#2210)

## Acceptance criteria

- [x] Every commit above is taken or adapted, with a reason in the ledger
- [x] Upstream tests that come with a commit are green in the `calling` and `chatsvc` crates
- [x] Existing **Hub** and **Provider** tests stay green in the workspace run

## Notes

- The engine reports who presents a deck or a whiteboard. The **Hub** does not show it yet: ticket 10.
- The **Hub** still refuses to edit a forward, by its own check. That falls with the first criterion of ticket 10.
- The **Hub** offers no camera background yet, so `acf7cc32` has no visible effect.
- `UPSTREAM_CURSOR` does not move here. The next wave finds these five in the ledger.
- Not checked live: ticket 16.
