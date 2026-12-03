# Feature Spec: Hub Shell Layout Geometry

**Status:** ready-for-agent

## Problem Statement

When the **Hub** window is resized or maximised, stages leave empty vertical bands (especially **DraftProposal** Drafts) or stack controls on top of empty-state copy (Calls directory search over «Kein verbundener Call» / «No connected Call»). Column widths are hardcoded `px(...)` values scattered through shell and section renderers, so each fix is local and the next surface repeats the same failure. Chat-like reading areas also stretch unreadably wide on ultrawide displays. The **Hub** needs one named geometry contract so resize behaviour is predictable without becoming a Teams icon-rail or a CSS breakpoint app.

## Solution

Deliver **Variant B · Fill + Max-Measure** from the validated `hub-shell-layout` spike under ADR-0020. The **Hub** shell (labeled rail, workspace stage, optional inspector) fills remaining height and width from named `surface` geometry tokens. Section interiors that are cockpits or master-detail (**DraftProposal** Drafts, idle Calls) fill the stage; chat-like reading content uses a readable content max-measure (~920px) centred in the stage while chrome stays edge-to-edge. A hard minimum window size replaces collapsing the labeled rail. v1 proves the system on shell tokens + min window + Drafts height fill + Calls directory-search / empty-state non-overlap. Calendar column floors and Chat max-measure wiring follow in a later phase of the same effort; raw protocol XML in chat timelines stays a separate bug.

## User Stories

1. As a user, I want the **Hub** window to keep a labeled left rail at every size, so that sections stay readable without guessing icons (ADR-0017).
2. As a user, I want a hard minimum window size instead of a collapsing icon rail, so that chrome never jumps into a second navigation mode in v1.
3. As a user, I want the rail width to come from one shared geometry token, so that titlebar and rail stay aligned when the shell is redrawn.
4. As a user, I want the optional Calendar inspector width to come from the same geometry system, so that calendar inspection does not invent a third column width.
5. As a user, I want the workspace stage to claim all remaining width beside rail and inspector, so that maximising the window grows the working area instead of leaving dead chrome.
6. As a user, I want the workspace stage to claim all remaining height under the titlebar, so that maximising the window grows the working area vertically.
7. As a user, I want shell columns to use flex-fill / min-width-zero rules from the geometry system, so that nested panels can shrink without clipping or overlapping.
8. As a user, I want **DraftProposal** Drafts to keep a list column and a preview column that together fill the stage height, so that I never see a large empty band above the drafts content.
9. As a user, I want the Drafts list to scroll inside its column when there are many **DraftProposal**s, so that the preview and actions stay reachable without pushing the empty band problem back in.
10. As a user, I want the Drafts preview body to scroll inside the filled preview column, so that long draft text does not collapse the stage layout.
11. As a user, I want Drafts list width to come from a geometry token, so that Drafts does not hardcode a one-off pixel width in its renderer.
12. As a user, I want Drafts preview content to honour the content max-measure when that policy applies, so that ultrawide windows stay readable while the stage chrome still fills the window.
13. As a user, I want the Calls idle surface to show the directory search above the empty-state message without overlap at every supported window size, so that «Kein verbundener Call» / «No connected Call» stays fully readable.
14. As a user, I want the Calls empty state to fill the remaining height under the search field, so that the idle Calls stage looks intentional rather than a floating strip at the bottom.
15. As a user, I want the Calls side / directory column width to come from a geometry token, so that the call cockpit companion column does not hardcode a one-off width for layout geometry.
16. As a user, I want Calls idle content to honour the content max-measure for the main column when that policy applies, so that Variant B stays consistent with Drafts.
17. As a user, I want directory search focus and typing to keep working after layout fill rules land, so that geometry changes do not break Calls search behaviour.
18. As a user, I want the geometry system to distinguish fill sections from measure sections, so that cockpits stretch while long-reading surfaces can stay readable.
19. As a user, I want chat-like reading surfaces to be marked for content max-measure in the geometry policy (even if Chat wiring is phase 2), so that the contract is named before the transcript pass.
20. As a user, I want Calendar column readability floors deferred to phase 2, so that v1 stays focused on shell fill, Drafts, and Calls non-overlap.
21. As a user, I want Chat transcript max-measure wiring deferred to phase 2, so that v1 does not block on transcript redesign.
22. As a user, I want gold, navy, Inter, and the single filled-gold commit rule unchanged, so that ADR-0017 finish is not reopened by geometry work.
23. As a user, I want section behaviour (**Context** filter, command palette, join, send, accept **DraftProposal**) unchanged, so that only layout geometry moves.
24. As a user, I want visible **InterfaceLanguage** copy for Calls empty state and directory search to stay the existing bilingual strings, so that this pass does not rewrite product copy.
25. As a user, I want no new rail sections and no removed rail sections, so that navigation jobs stay the same.
26. As a user, I want the **MeetingStage** web page chrome left alone, so that Teams / Meet / Jitsi pages are not reflowed by Hub shell tokens.
27. As a user, I want no user-draggable splitters in v1, so that panel sizes stay token-driven and predictable.
28. As a user, I want no web-style breakpoint collapse of the rail in v1, so that one geometry contract covers narrow through wide within the minimum window.
29. As a user, I want geometry tokens to be the only source of shell column widths for rail, inspector, Drafts list, and Calls side, so that new surfaces stop inventing `px(...)` stacks for those roles.
30. As a user, I want a content max-measure token near 920px (as in spike Variant B), so that measure sections share one readable width.
31. As a user, I want padding and gap tokens available from the geometry system where the shell already needs consistent insets, so that Variant B density is not re-hardcoded per renderer.
32. As a user, I want the minimum window size large enough that Drafts and Calls v1 proofs still hold without overlap, so that the floor matches the spike’s narrow preset intent (~1024×640 class).
33. As a user, I want maximised / wide windows to keep Drafts filled and Calls non-overlapping, so that the wide spike preset behaviour lands in product.
34. As a user, I want Settings studio column widths left functionally intact unless they already share a named token role, so that Settings Studio (Variant A) is not redesigned here.
35. As a user, I want call-cockpit widget placement persistence unchanged, so that geometry tokens do not reset the user’s cockpit layout.
36. As a user, I want raw protocol XML in chat timelines out of this effort, so that a separate bug track owns that content defect.
37. As a user, I want DPI / fractional-scale polish deferred, so that v1 geometry is logical pixels and tokens first.
38. As a developer, I want one `surface` geometry seam for tokens and fill-vs-measure policy, so that tests assert layout contract without GPUI pixel snapshots.
39. As a developer, I want shell and section renderers to consume those tokens, so that hardcoded rail / inspector / Drafts / Calls-side widths for those roles disappear from the v1 proof paths.
40. As a developer, I want failing-then-passing tests on the `surface` geometry API before wiring, so that TDD holds for the layout contract.

## Implementation Decisions

- **Validated prototype winner:** Variant B (**Fill + Max-Measure**) from `spikes/hub-shell-layout`. Variant A (strict flex-fill without content measure) and Variant C (dense studio token set) are rejected for `main`. Spike CSS tokens that encode the decision (trim):

  ```css
  /* Variant B — from spikes/hub-shell-layout */
  --rail-w: 220px;
  --inspector-w: 300px;
  --drafts-list-w: 300px;
  --calls-side-w: 340px;
  --pad: 18px;
  --gap: 14px;
  --measure: min(920px, 100%);
  ```

- **ADR-0020** is the geometry decision; **ADR-0017** remains the finish bar (colour, type, gold roles). This spec does not reopen Teams-clone chrome.
- **Single automated seam: `surface` shell geometry.** Extend the Hub surface module with named geometry tokens (rail width, stage minimums as needed, inspector width, Drafts list width, Calls side width, content max-measure, shared pad/gap as required) and a section layout policy that marks shell/cockpit/**DraftProposal** Drafts / Calls idle as **fill**, and chat-like reading as **max-measure**. Automated tests assert those tokens and policies only on `surface`.
- **ADR-0020 wording refined for tests:** ADR text mentions `HubController` + `surface`; agreed automated seam for this feature is **`surface` only**. `HubController` keeps existing behaviour (sections, inspector visibility, directory search, drafts listing). Shell/GPUI wiring consumes `surface` geometry; it is not a second automated seam. Minimum window size is expressed as a `surface` (or adjacent shell-constant owned by the geometry module) value the window open path applies.
- **v1 proof surfaces:** (1) shell token consumption for rail / stage fill / inspector width, (2) hard minimum window size, (3) Drafts list+preview fill remaining stage height with no empty band, (4) Calls directory search stacked above empty state with no overlap at min and wide sizes.
- **Phase 2 (same effort, later tickets):** Chat transcript content max-measure wiring; Calendar grid minimum column readability floor. Named in policy now; not required to close v1.
- **No schema change. No new secrets. No new provider protocols.** Zero-token Teams rules unchanged (ADR-0004 / ADR-0018).
- **No draggable splitters and no icon-collapsed rail in v1.**

## Testing Decisions

- **What makes a good test:** Assert observable geometry contract values and fill-vs-measure policy from the `surface` module. Do not render GPUI, do not snapshot pixels, do not treat shell closures or `HubController` as a second geometry seam.
- **Seam:** `surface` shell geometry only. Every checkbox that names the geometry system or shell tokens must have a RED→GREEN test on that seam. Hub-named user-facing layout behaviour is accepted when the policy/token contract is green and shell wiring consumes it; do not invent Provider seams for chrome layout.
- **Prior art:** `surface` chrome-role unit tests from Hub Surface System (ADR-0017); settings-studio / today controller tests remain the pattern for behaviour, not for this geometry pass.

Cover at least: rail / inspector / Drafts list / Calls side / content max-measure tokens exist and match the Variant B decision band; fill policy applies to Drafts and Calls idle; max-measure policy is declared for chat-like reading; minimum window size constant is exposed; teal/brand paint rules are untouched (no regression into chrome-role tests).

## Out of Scope

- Variant A strict flex-fill without content measure, and Variant C dense-studio token set, as the product default.
- Icon-collapsed rail, breakpoint navigation modes, or user-draggable panel splitters in v1.
- Redesigning Calendar week/month grid geometry (column floors are phase 2 only).
- Wiring Chat transcript max-measure in v1 (phase 2); fixing raw protocol XML in chat timelines (separate bug).
- Restyling **MeetingStage** provider pages; reopening ADR-0017 colour / type / gold rules.
- Changing **DraftProposal** accept/discard behaviour, Calls directory search providers, or Settings Studio master-detail structure.
- DPI / fractional scaling epic; GPUI render or pixel snapshot tests.

## Further Notes

- Glossary: **Hub**, **Call**, **DraftProposal**, **Conversation**, **MeetingStage**, **Settings**, **Context**, **InterfaceLanguage**, **Account**, **Provider**.
- Primary visual reference: `spikes/hub-shell-layout` (**Variant B · Fill + Max-Measure**), presets Eng / Normal / Breit and scenes Drafts / Calls / Chat.
- Governing ADRs: [ADR-0020](../../adr/0020-hub-shell-layout-geometry.md), [ADR-0017](../../adr/0017-hub-surface-system.md), [ADR-0002](../../adr/0002-rust-gpui-greenfield-and-linux-first.md).
- Follow-up: `/to-tickets` for vertical slices (tokens → min window → Drafts fill → Calls non-overlap → phase-2 Chat/Calendar).
