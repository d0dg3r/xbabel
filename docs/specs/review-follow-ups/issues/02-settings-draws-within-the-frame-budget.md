# 02: Settings draws within the frame budget

**What to build:** **Settings** costs about 18 ms per frame to draw (p50), against 2–5 ms in every other section. Attribute the cost first (`docs/agents/frame-budget.md`: probe the **Settings** render path, or profile it), quote the attribution under `## Comments`, then fix what it names. If the attribution points at GPUI itself rather than **Hub** code, stop and report.

**Blocked by:** 01

**Touches:** `crates/xbabel-app/src/ui_settings/` (narrowed by the attribution)

**Status:** done

- [x] The attribution (which part of the **Settings** render costs what) is quoted under `## Comments`.
- [x] `scripts/dev/frame-budget.sh 3 3` shows **Settings** draw p95 within 16 ms; the output line is quoted under `## Comments`.
- [x] **Settings** shows the same **Account**s, sources and controls as before.
- [x] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.

## Comments

**Attribution (2026-12-09).** The app was kept on **Settings** (Accounts area: 5 **Account**s, 13 calendar sources, 2 Teams sessions) and measured three ways.

- `[DEBUG-s02]` timing around `render_settings`: the whole Hub render took p50 1.5 ms (nav 0.5 ms, Account master 0.1 ms, Account detail 0.4 ms). The **Hub** code that builds the tree is not the cost.
- Leaving parts out of the tree (draw p50, pinned on Settings): everything 19.5 ms; without Settings content 2.1 ms; without the Account detail card 12.3 ms; without the calendar sources card 12.8 ms; without both 4.9 ms; without nav, Account master, Teams card or chat card no change. Inside the sources card, row text, the left half and the buttons each took a similar share; no single element type stood out.
- 151 gdb stack samples of the GPUI main loop: 58 of the 74 draw samples were in taffy `compute_root_layout`, 14–16 `compute_flexbox_layout` frames deep. Text shaping and paint barely showed up.

So the cost is GPUI's layout pass, but the cause is how the Hub lays out the Settings detail column. `settings-detail-column`, `settings-detail-scroll` and every card in it took their width from stretching. At each stretched level taffy measures the cards again under a different width, so the deep detail column is laid out several times per frame. With a definite width (`w_full`) on the column, the scroll column and each card: draw p50 18.4 → 7.9 ms and p95 22.0 → 10.9 ms in the same pinned run. A width only on the cards gave 14.8 ms; a width only on the columns gave 11.6 ms. Removing `h_full` from the outer wrappers doubled the cost (40 ms), which points the same way.

**Fix.** `w_full()` on `settings-detail-column`, `settings-detail-scroll` and the six cards in `ui_settings/studio.rs` and `ui_settings/accounts.rs`. Widths are the same as before (the stretch width, still capped by `max_w(820)`), and every **Account**, source and control is still rendered. Nothing else changed.

**Measurement** `scripts/dev/frame-budget.sh 3 3` (load 6.0 before, 5.0 after):

```
Settings      809      7.9       9.0      15.2      3.4     17.2
GREEN: draw p95 7.9 ms (budget 16 ms), 0 stalls over 100 ms outside drawing
```
