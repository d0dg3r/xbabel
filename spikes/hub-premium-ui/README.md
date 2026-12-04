# Spike — Hub Premium UI („Obsidian Craft“)

PROTOTYPE. Throwaway. Interactive HTML design spike validating the **Obsidian Craft** visual system and interaction model for **xbabel**, designed to replace ADR-0017's saturated navy+gold palette with a Linear / Zed / Raycast-grade desktop aesthetic.

## Question

How should **xbabel** look and feel to deliver a calm, razor-sharp, multi-source communication hub that feels **100× better than Microsoft Teams** across **Chats**, **Today**, **Calendar**, **Calls**, **Drafts**, and **Settings**?

## Key Decisions Validated in This Spike

1. **Obsidian / Graphite Elevation Ladder + Champagne Gold (`#D4A84B`)** replacing `#091024` / `#16244C` / `#F5C542` (ADR-0017).
2. **Inset Workspace Shell**: Deepest `#0A0C0F` chrome (42px Topbar + 52px Icon-Rail) framing a lifted `#111419` rounded workspace with 1px hairline borders.
3. **Multi-Source Clarity without Sticker Noise**: Unified inbox with 14px Provider micro-icons anchored to avatars + explicit `"Antworten als …"` identity strip in the composer.
4. **Pro-Stream Chats**: Left-aligned grouped message stream, 2px Champagne Gold accent bar for own messages, `JetBrains Mono` code cards with copy action, and inline Babelfish draft banner.
5. **Four Core UX Upgrades**:
   - Keyboard-first triage (`J`/`K`, `1`–`6`, `Ctrl+K` Universal Command Bar, `Ctrl+.` Inspector toggle)
   - Persistent Live-Meeting / Call Pill in the topbar
   - Consistent Right Context Inspector (person profile, shared mails, shared events)
   - Upgraded Composer with explicit account context and inline draft access

## Run

```bash
xdg-open spikes/hub-premium-ui/index.html
```

Use the bottom-right theme switcher (or `?theme=obsidian|indigo|legacy`) to compare **Obsidian Craft** directly against **Obsidian Indigo** and the previous **ADR-0017 Navy** palette.
