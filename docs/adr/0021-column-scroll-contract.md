# Independent Column Scrolls

When a Hub stage has more content than the window height, **each overflowing content column scrolls on its own**. The rail, titlebar, area navigation, and stage headers stay fixed. Settings master-detail is the first proof: account master and detail each own an `overflow_y` scroll; they do not share one stage scrollbar, and the master does not clip without a scrollbar.

## Considered Options

- **One stage scroll (spike Variant B):** rejected — side-by-side columns jump together; scanning a long account list moves the detail out of view.
- **Detail-only with master clip + search (spike Variant C):** rejected — accounts become unreachable without typing; overflow is easy to miss.
- **Independent pane scrolls (spike Variant A):** chosen — matches Teams-style master-detail and keeps rail/area chrome stable while either column overflows.

## Consequences

- Scroll ownership is a named contract next to ADR-0020 geometry (fill / max-measure). Tokens stay in `surface`; renderers apply `min_h_0` on the flex chain and `overflow_y_scroll` only on the owning pane.
- Spike: `spikes/column-scroll-contract` (Variant A). Same rule applies to other multi-column stages (Drafts list/preview, Calls side/main) unless a later ADR says otherwise.
- MeetingStage web pages stay out of Hub chrome scroll rules (ADR-0017).
