# 02: Attribute the cost during a Call

**What to build:** Find where the frame time goes under the load of ticket 01, before any fix. Use the method of review-follow-ups 02 (`docs/agents/frame-budget.md`): `[DEBUG-…]` timings around the suspects, leaving parts out of the tree, gdb stack samples of the GPUI main loop. Quote the attribution under `## Comments` and say which of tickets 03, 04 and 05 it confirms. If the cost sits in GPUI itself rather than **Hub** code, stop and report. Debug timings are removed before commit. See [spec](../spec.md).

**Blocked by:** 01

**Touches:** none committed (debug probes are removed)

**Status:** ready-for-human

- [ ] The attribution covers at least: repaint count per second, picture conversion and upload, the byte copy on the UI side, and the render of the current **HubSection**, each with its measured share.
- [ ] It is measured in Chats (no tile visible) and in Calls (tiles visible).
- [ ] The comment names for each of tickets 03, 04 and 05: confirmed, or not confirmed with the numbers.
- [ ] `git grep DEBUG-` finds nothing new.

## Comments

- 2026-12-11: Deferred by the owner until the README pictures are done. The synthetic load of ticket 01 stayed inside the budget (all-sections draw p95 10.2 ms, Calls p95 13.6 ms), so attribution needs a measurement during a real Teams Org **Call**, which takes the owner's desktop.
