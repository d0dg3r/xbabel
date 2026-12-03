# 04: Calls idle — kein Overlap

**What to build:** On idle Calls, the directory search sits above the empty-state copy («Kein verbundener Call» / «No connected Call») with no overlap at minimum and wide window sizes. The empty state fills the remaining height under the search field. The Calls side / directory column width comes from the `surface` Calls-side token; the main column honours content max-measure. Directory search behaviour and bilingual empty-state strings stay as they are.

**Blocked by:** 02 · Shell verdrahten — Fill + Min-Fenster

**Status:** ready-for-agent

- [ ] Hub Calls side / directory column width comes from the `surface` Calls-side token.
- [ ] `surface` keeps Calls idle marked **fill**, with main-column content under the **max-measure** policy for Variant B.
- [ ] Hub Calls idle stacks directory search above the empty state with no overlap; empty state fills remaining height under search.
- [ ] Existing bilingual Calls empty-state and directory-search copy remain; headless tests at the `surface` seam cover Calls fill/side/measure contract (shell wiring is not a second geometry seam).
