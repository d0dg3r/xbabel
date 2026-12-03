# Feature Spec: Column Scroll Contract

**Status:** ready-for-agent

## Problem Statement

When the **Hub** window is shorter than the content of a multi-column stage, it is unclear which pane moves. **Settings** (Teams Studio master-detail) may look finished in a tall window, then clip, grow the window, or leave the wrong column without a scrollbar once many **Account**s or a long detail pane overflow. Geometry fill and max-measure (ADR-0020) already name widths and height fill, but they do not name **who owns vertical overflow**. Without that contract, each renderer invents a different scroll story, and the user cannot reliably reach every **Account** or every detail field without losing the fixed rail and area chrome.

## Solution

Deliver **Variant A · Independent pane scrolls** from the validated `column-scroll-contract` spike under ADR-0021. In a multi-column **Hub** stage, each overflowing content column owns its own vertical scrollbar. The labeled rail, titlebar, **Settings** area navigation, and stage headers stay fixed and never scroll with content. **Settings** is the v1 proof: the **Account** master list and the detail / catalog pane each scroll independently when the window is shorter than their content. Shell wiring applies the flex height chain (`flex_1` / `min_h_0`) and puts `overflow_y_scroll` only on the named owners. One stage scrollbar for the whole settings body, and master-clip-without-scrollbar, stay rejected.

## User Stories

1. As a user, I want the left **Hub** rail to stay fixed when **Settings** content overflows, so that I can always switch sections without scrolling chrome.
2. As a user, I want the top titlebar and command palette trigger to stay fixed when stage content overflows, so that global chrome does not move with a list.
3. As a user, I want the **Settings** area navigation (**Account**s, Hub, **Babelfish**, **HubBackup**) to stay fixed while the master or detail overflows, so that I can change area without hunting for a shared stage scrollbar.
4. As a user, I want the **Settings** stage header (title and primary connect action) to stay fixed above the master-detail split, so that the page identity does not scroll away.
5. As a user, I want the **Account** master list to get its own vertical scrollbar when there are more **Account**s than fit in the column, so that every configured **Account** stays reachable.
6. As a user, I want the **Settings** detail / provider-catalog pane to get its own vertical scrollbar when its content is taller than the column, so that long detail and onboarding forms stay reachable without moving the master list.
7. As a user, I want scrolling the **Account** master not to move the detail pane, so that I can scan identities while keeping the open detail in place.
8. As a user, I want scrolling the detail pane not to move the **Account** master, so that my place in the list survives reading a long form.
9. As a user, I want that behaviour to hold at the minimum window height from the geometry contract, so that a short window still exposes both scroll owners instead of clipping.
10. As a user, I want that behaviour to hold when many **Account**s are configured across **Work** and **Personal**, so that density does not force a second scroll model.
11. As a user, I want that behaviour to hold when the selected **Account** detail is long (status, capabilities, **CalendarSource**s, actions), so that detail overflow is owned by the detail column.
12. As a user, I want that behaviour to hold when the 14-**Provider** catalog and onboarding form are open in the right pane, so that catalog mode uses the same detail scroll owner.
13. As a user, I want **Settings** search and **Account** selection to keep working after scroll ownership lands, so that layout rules do not break studio behaviour from Settings Studio.
14. As a user, I want the Calendar Inspector visibility rules unchanged, so that **Settings** still owns the full stage width when open.
15. As a user, I want **DraftProposal** Drafts to keep independent list and preview scroll owners when those columns overflow, so that Drafts matches the same independent-pane rule already implied by geometry stories.
16. As a user, I want idle Calls companion / side content that overflows to scroll inside its column, so that Calls does not invent a whole-stage scroll for companion panes.
17. As a user, I want the Calls main empty-state / directory stack to keep its non-overlap geometry rules, so that scroll ownership does not reopen ADR-0020 Calls layout.
18. As a user, I want chat-like reading surfaces to keep content max-measure from ADR-0020, so that this pass does not stretch transcripts edge-to-edge.
19. As a user, I want no single scrollbar that moves master and detail together, so that Variant B from the scroll spike does not become product behaviour.
20. As a user, I want the **Account** master never to clip overflow without a scrollbar while relying on search alone, so that Variant C from the scroll spike does not become product behaviour.
21. As a user, I want gold, navy, Inter, and the single filled-gold commit rule unchanged, so that ADR-0017 finish is not reopened by scroll work.
22. As a user, I want shell geometry tokens (rail, inspector, Drafts list, Calls side, max-measure, min window) unchanged in meaning, so that ADR-0020 stays the width/fill bar and ADR-0021 only adds overflow ownership.
23. As a user, I want section behaviour (**Context** filter, command palette, connect **Account**, **HubBackup**, accept **DraftProposal**) unchanged, so that only scroll ownership moves.
24. As a user, I want visible **InterfaceLanguage** copy unchanged by this pass, so that no new bilingual strings are required for the scroll contract.
25. As a user, I want the **MeetingStage** web page left alone, so that provider pages are not given Hub chrome scroll rules.
26. As a user, I want no user-draggable splitters introduced by this pass, so that column sizes stay token-driven.
27. As a developer, I want one `surface` scroll-ownership seam naming which chrome never scrolls and which content panes own `OwnScrollbar`, so that tests assert the contract without GPUI pixel snapshots.
28. As a developer, I want **Settings** studio named as the v1 proof surface for independent master and detail owners, so that the first wiring target is unambiguous.
29. As a developer, I want Drafts list/preview and Calls side/main declared in the same policy where they are multi-column content panes, so that later wiring does not invent a second vocabulary.
30. As a developer, I want shell and section renderers to consume that policy so `overflow_y_scroll` appears only on owning panes after a correct `min_h_0` flex chain, so that scrollbars actually appear when content overflows.
31. As a developer, I want failing-then-passing tests on the `surface` scroll API before wiring, so that TDD holds for the contract.
32. As a developer, I want rejected policies (stage-unity scroll, detail-only with master clip) named in the contract docs, so that a later change cannot silently revive them without a new ADR.

## Implementation Decisions

- **Validated prototype winner:** Variant A (**Independent pane scrolls**) from `spikes/column-scroll-contract`. Variant B (one stage scroll) and Variant C (detail-only, master clips + search) are rejected for `main`. Spike trim that encodes ownership (from the prototype’s Variant A CSS):

  ```css
  /* Variant A — independent panes; rail / area-nav never scroll */
  .area-nav { overflow: hidden; }
  .master-body { overflow-y: auto; }   /* Account list owner */
  .detail { overflow-y: auto; }        /* detail / catalog owner */
  .split { overflow: hidden; min-height: 0; }
  ```

- **ADR-0021** is the scroll-ownership decision. **ADR-0020** remains the geometry / fill / max-measure bar. **ADR-0017** remains the finish bar. This spec does not reopen Teams-clone chrome or Settings Studio structure (master-detail stays Variant A from `settings-shell`).
- **Single automated seam: Hub `surface`.** Extend the surface module with a named scroll-ownership policy: chrome roles that **never** scroll (rail, titlebar, **Settings** area navigation, stage headers) and content panes that **own** vertical overflow (`OwnScrollbar`) for **Settings** master, **Settings** detail, and the existing multi-column peers (Drafts list, Drafts preview, Calls side / companion as applicable). Automated tests assert those policies only on `surface`.
- **Shell / GPUI wiring consumes the policy** and is not a second automated seam. Wiring means: flex children that must shrink use `min_h_0`; only policy owners receive `overflow_y_scroll`. `HubController` stays the behaviour seam for **Settings** selection, areas, search, and catalog mode; it does not become the scroll test seam.
- **v1 proof surface:** **Settings** Accounts master-detail (and catalog mode in the detail column) at minimum window height with overflowing master and overflowing detail. Drafts / Calls policy entries may land in the same `surface` API in v1 even if their renderer wiring is already partially present; do not weaken Settings as the proof.
- **No schema change. No new secrets. No new provider protocols.** Zero-token Teams rules unchanged (ADR-0004 / ADR-0018).
- **No new visible copy** required for the contract itself.

## Testing Decisions

- **What makes a good test:** Assert observable scroll-ownership policy from the `surface` module (which roles never scroll; which panes own a scrollbar). Do not render GPUI, do not snapshot pixels, do not treat shell closures or `HubController` as a second scroll seam.
- **Seam:** `surface` only. Every checkbox that names the scroll contract or pane owners must have a RED→GREEN test on that seam. Hub-named user-facing scroll behaviour is accepted when the policy is green and shell wiring consumes it.
- **Prior art:** `surface` geometry and chrome-role unit tests from Hub Shell Layout Geometry and Hub Surface System; Settings Studio / Hub Settings controller tests remain the pattern for behaviour, not for this scroll pass.

Cover at least: **Settings** master and detail are `OwnScrollbar`; rail, area navigation, and stage header are `Never`; rejected stage-unity and master-clip policies are not the product default; Drafts list/preview (and Calls side where named) are declared with the same ownership vocabulary; geometry tokens and fill-vs-measure policy remain intact.

## Out of Scope

- Variant B one-stage scroll and Variant C detail-only / master-clip as product defaults.
- Redesigning Settings Studio structure, the 14-**Provider** catalog contents, or **HubBackup** flows.
- Reopening ADR-0020 token values, min window size, or Calls non-overlap / Drafts fill proofs except where scroll ownership must sit on those columns.
- Icon-collapsed rail, breakpoint navigation, or user-draggable splitters.
- Restyling **MeetingStage** provider pages; reopening ADR-0017 colour / type / gold rules.
- DPI / fractional scaling epic; GPUI render or pixel snapshot tests.
- New **InterfaceLanguage** catalog strings solely for describing scrollbars.

## Further Notes

- Glossary: **Hub**, **Settings**, **Account**, **Provider**, **Context**, **Session**, **DraftProposal**, **Call**, **MeetingStage**, **InterfaceLanguage**, **HubBackup**, **CalendarSource**.
- Primary visual reference: `spikes/column-scroll-contract` (**Variant A · Independent pane scrolls**), presets Kurz / Normal / Hoch with Viele Konten + Langes Detail.
- Governing ADRs: [ADR-0021](../../adr/0021-column-scroll-contract.md), [ADR-0020](../../adr/0020-hub-shell-layout-geometry.md), [ADR-0017](../../adr/0017-hub-surface-system.md), [ADR-0002](../../adr/0002-rust-gpui-greenfield-and-linux-first.md).
- Related done specs: [Hub Shell Layout Geometry](../hub-shell-layout/spec.md), [Settings Studio & App Frame](../settings-studio/spec.md).
- Tickets: `issues/01` surface scroll ownership → `issues/02` Settings independent panes (blocked by 01) → `issues/03` Drafts/Calls wiring gaps (blocked by 01, parallel to 02).
