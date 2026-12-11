# Feature Spec: Call Cockpit Obsidian UI

**Status:** done

## Problem Statement

The active **Call** cockpit in the **Hub** currently stacks four redundant chrome bars above the media stage (global topbar **Call** pill, amber active-call banner with duplicate Hang up and quality readout, full-width `Search DirectoryPerson → Call …` + widget-toggle row, and `Session window` bar with duplicate quality text and text-only media buttons). Companion widget headers (`Chat`, `Kalender`, `Mails`) expose raw text slot buttons (`Unten`, `Rechts ↑`, `Rechts ↓`, `-`) and permanent ASCII `::` handles, camera-off tiles render as empty dark boxes, the shared screen spends a dedicated header row, and companion widget bodies (`In-Call-Chat`, `Kalender`, `Mails`) look like unstyled alpha logs with repeated `Participant:` rows in 1:1 calls.

## Solution

Bring the active **Call** cockpit to a cohesive **Obsidian Craft** (`#0A0C0F` / `#111419` / `#14181F` / `#191E27`, 1px hairline borders, Champagne Gold `#D4A84B` accents, Lucide SVG icons) standard:

1. **Single 36px Call header & banner deduplication:** Suppress the global amber active-call banner while the user is already on the **Calls** tab. Render one 36px header bar above the stage with the **Call** title, a compact signal-quality icon (with hover tooltip for RTT and packet loss), a `user-plus` icon popover for searching/calling a person (replacing the raw `DirectoryPerson` placeholder), Lucide icon toggles for `Chat`, `Kalender`, and `Mails`, and a `rotate-ccw` layout-reset icon.
2. **Obsidian-glass Floating Control Dock:** Place active media controls in a translucent bottom-center floating dock inside the media stage (always subtly visible, full opacity on hover): a Mic/Mute + Audio/Noise split-button, a Camera + Camera-picker split-button, a Screen-Share button with live indicator, a hairline divider, and a red `phone-off` Hang-up button.
3. **Stage polish:** Render camera-off remote tiles with centered monogram avatar circles, speaking-ring highlights, and dark glass name/status pills. Render shared screens edge-to-edge with a floating top-left live-share pill (including a quick stop icon). Shrink the remote camera strip during screen share to a compact ~36px participant-chip row whenever all remote cameras are off, and add a collapse toggle.
4. **Companion widget chrome & content polish:** Replace `Unten`, `Rechts ↑`, `Rechts ↓`, `-`, and permanent `::` text in each widget header with a Lucide widget icon, hover-only `grip-vertical` drag indicator, a 3-button schematic mini-dock icon segment (active slot in Champagne tint), and an `×` close icon. Style **In-Call-Chat** with dimmed timeline dividers for call system events, Pro-Stream messages (own messages with Champagne wash), and a framed composer with a Champagne `send` icon button. In 1:1 calls, omit the redundant `Participant:` chip row in `Kalender` and `Mails` (displaying the **Participant** display name in the panel header instead) and only render participant switcher chips for 2+ participants; upgrade `Kalender` free slots with `clock` and `calendar-plus` icons and `Mails` missing-identity state with a calm icon empty state.

## Design Decisions (Confirmed via Interactive Prototype)

- **Top chrome:** One 36px header bar over the stage; global call banner hidden while on the **Calls** tab.
- **Control dock:** Floating glass pill bottom-center in the stage, always subtly visible (full opacity on hover); widget toggles stay in the 36px header.
- **Dock controls:** Mic + Audio/Noise split-button, Camera + Picker split-button, Screen-Share toggle with live dot, divider, red Hang-up.
- **Slot controls:** Compact 3-icon schematic mini-dock segment (`bottom`, `right-top`, `right-bottom`) + `×` close, retaining full drag-and-drop on the header.
- **Stage during share:** Smart camera strip (16:9 tiles when any remote camera is on; 36px participant chips when all remote cameras are off; collapsible) + floating top-left live-share pill.
- **Stage without any camera (revised 2026-12-11):** With no camera on (no remote tile with video, no self view) and no shared screen, the stage shows the 36px participant chip strip instead of large monogram tiles. With a widget in the bottom slot, the stage is only as tall as the strip plus room for the control dock, and that widget takes the rest of the height. The shared screen starts at the stage's top edge.
- **Widget bodies:** Pro-Stream chat + dimmed system events + framed icon composer; 1:1 calls hide redundant `Participant:` chips; `Kalender` and `Mails` use Lucide icons and clean empty states.

## Tickets

- [01: Call Cockpit Lucide & Mini-Dock SVG Icons](issues/01-call-cockpit-lucide-icons.md)
- [02: Single 36px Call Header & Active-Tab Banner Deduplication](issues/02-single-call-header-and-banner-dedup.md)
- [03: Obsidian-Glass Floating Control Dock](issues/03-floating-control-dock.md)
- [04: Stage Monogram Avatars, Floating Share Badge & Smart Camera Strip](issues/04-stage-avatars-share-badge-and-smart-strip.md)
- [05: Companion Widget Mini-Dock Icons & Content Polish](issues/05-companion-widget-dock-icons-and-polish.md)
