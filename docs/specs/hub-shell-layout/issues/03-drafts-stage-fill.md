# 03: Drafts — Stage-Höhe füllen

**What to build:** On Drafts, the **DraftProposal** list column and preview column together fill the remaining stage height at every supported window size (no large empty band above the content). The list width comes from the `surface` Drafts-list token; the preview honours content max-measure under Variant B while stage chrome stays edge-to-edge. List and preview bodies scroll inside their filled columns. Accept / discard behaviour for **DraftProposal**s is unchanged.

**Blocked by:** 02 · Shell verdrahten — Fill + Min-Fenster

**Status:** ready-for-agent

- [ ] Hub Drafts list column width comes from the `surface` Drafts-list token (no one-off hardcoded list width for that role).
- [ ] `surface` keeps Drafts marked **fill**, and Drafts preview content is under the **max-measure** content policy for Variant B.
- [ ] Hub Drafts list + preview claim the remaining stage height (fill proof); scrolling stays inside those columns.
- [ ] Headless tests at the `surface` seam cover Drafts fill policy, list token, and measure policy; shell/Drafts wiring consumes them and is not a second geometry seam.
