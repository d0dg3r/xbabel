# Spike — Call Stage & Companion Layouts (throwaway)

PROTOTYPE. Throwaway. Three structural variants of the active 1:1 **Call** surface, the 3-part In-Call companion (**Conversation** Chat, **Person**-linked **MailMessage**s, and **UnifiedEvent** / **Kalender**), and the **DirectoryPerson** search → 1:1 **Call** flow. Not production.

Verdict: **Variant B (`Modulares Widget-Cockpit · Default`)** chosen (compact toolbar **DirectoryPerson** search dropdown, collapsible & repositionable 3-slot `Chat`/`Mails`/`Kalender` widgets with automatic grid space reclamation, persisted in **Hub** config). A and C stay here as comparison reference. See [`teams-live-1to1-calling/spec.md`](../../docs/specs/teams-live-1to1-calling/spec.md).

Question: Which layout best balances Teams-grade video/screen-share visibility with live chat, mail history, and calendar scheduling during a 1:1 **Call**?

- **A (`65/35 Split · 3-Tab-Panel`)**: Media stage left (65%) with floating bottom dock; collapsible 3-tab panel right (`Chat` | `Mails` | `Kalender`); inline `DirectoryPerson` search bar in the header.
- **B (`Modulares Widget-Cockpit · Default`)**: Default view. Top toolbar combines compact `DirectoryPerson` search dropdown (frees the full cockpit width when closed), quick widget toggle pills (`Chat`, `Mails`, `Kalender`, `Reset`), and call controls. Widgets dock to `Unten`, `Rechts ↑`, or `Rechts ↓`, can be collapsed individually (automatically giving freed height/width back to the media stage or remaining widgets), and can be repositioned by dragging their header or via slot buttons.
- **C (`Cinema-Stage · Kontext-Drawer`)**: Full-bleed media stage for maximum shared-screen space; slim floating dock with direct `Chat` / `Mails` / `Kalender` drawer toggles and modal `DirectoryPerson` search.

```bash
xdg-open spikes/call-stage-variants/index.html
```

Opens on **Variant B** by default. Switch with the bottom gold bar, `←` `→`, or `?variant=A|B|C`.
