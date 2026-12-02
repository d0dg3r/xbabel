# 08: Modular In-Call Widget Cockpit (Variant B) & Layout Persistence

**What to build:** The active **Call** surface presents the validated Variant-B 3-slot modular widget cockpit (`Chat`, `Mails`, `Kalender`) where each widget can be collapsed to reclaim space or repositioned across slots and remembered across restarts.

State shape validated in the Variant-B prototype (`spikes/call-stage-variants`):

```rust
enum CompanionWidget { Chat, Mails, Kalender }
enum CockpitSlot { Bottom, RightTop, RightBottom }
struct WidgetPlacement { slot: CockpitSlot, open: bool }
// Default: Chat -> Bottom (open), Mails -> RightTop (open), Kalender -> RightBottom (open)
// Moving a widget into an occupied slot swaps slots with the existing occupant.
```

**Blocked by:** 03: Live Org Realtime Chat & Unblocked In-Call Messaging, 04: Async Calling Seam, Live Org 1:1 Audio Call & Incoming Ring Banner

**Status:** ready-for-agent

- [ ] Hub (`HubController` / Hub UI): Default cockpit layout mounts `Chat` in `Unten`, `Mails` in `Rechts ↑`, and `Kalender` in `Rechts ↓`, with live In-Call `Chat` usable immediately beside active **Call** media.
- [ ] Hub (`HubController` / Hub UI): Toolbar widget toggle pills (`Chat` with unread badge, `Mails`, `Kalender`, `Reset`) and per-widget collapse (`–`) hide/show widgets and dynamically reclaim 100% height (when `Unten` is collapsed), 100% width (when both right slots are collapsed), or 100% media stage (when all three are collapsed).
- [ ] Hub (`HubController` / Hub UI): Moving a widget via header drag-and-drop or slot buttons (`Unten`, `Rechts ↑`, `Rechts ↓`) swaps with any existing occupant; `Reset` restores defaults.
- [ ] Hub & Store (`HubController` + `xbabel-store`): Widget open and slot placements persist to **Hub** configuration and reload cleanly on startup.
- [ ] Headless test at the `HubController` / Hub UI seam and configuration round-trip seam.
