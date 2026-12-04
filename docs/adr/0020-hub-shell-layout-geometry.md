# Hub Shell Layout Geometry

The **Hub** keeps ADR-0017’s surface language (navy, gold, typography, one filled gold commit) and adds a separate geometry contract: a named shell layout (Rail / Stage / optional Inspector) owned at the `HubController` + `surface` token seam so stages fill remaining space on resize without overlapping controls. Pixel widths and stage min-sizes are tokens, not one-off `px(...)` stacks in each renderer. ADR-0017 remains the finish bar; this ADR is the resize/fill bar.

## Considered Options

- **Bugfix only at Calls/Drafts/Chat:** rejected — overlapping and empty stages return whenever another surface hardcodes columns.
- **Web-style breakpoints / a rail that collapses to icons only when narrow:** rejected — hard minimum window size instead of collapsing chrome. The rail is icons at every width ([ADR-0023](0023-icon-rail.md)), not a labeled rail that shrinks.
- **User-draggable panel splitters in v1:** deferred — tokens and fill rules first.
- **Always stretch content edge-to-edge on ultrawide:** rejected for chat-like reading surfaces — hybrid: shell fills; transcript/long text uses a readable max measure; calendar keeps a grid with a minimum column readability floor (phase 2).

## Consequences

- First delivery proves the system on shell fill + **Calls** directory-search overlap + **Drafts** stage height; Chat readable measure and Calendar column floors follow in a later phase of the same effort.
- Spike `spikes/hub-shell-layout` chose **Variant B (Fill + Max-Measure)**; automated seam for tokens and fill-vs-measure policy is the Hub `surface` module (shell wiring consumes it; see `docs/specs/hub-shell-layout/spec.md`).
- Raw protocol XML in chat timelines is **out of scope** here (separate bug track).
- **MeetingStage** web pages stay out of Hub chrome geometry (ADR-0017).
