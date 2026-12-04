# Feature Spec: Hub Obsidian Craft UI

**Status:** ready-for-agent

## Problem Statement

Even after the `hub-surface-system` and `hub-reference-surfaces` passes, the **Hub** looks unfinished compared to modern crafted desktop tools (Linear, Zed, Raycast) and does not yet deliver a clearly superior daily experience to Microsoft Teams. The saturated navy (`#091024`) and royal-blue cards (`#16244C`) feel heavy and flat, the typography lacks medium weight and monospace precision, vector icon craftsmanship is incomplete, and key daily workflows — keyboard chat triage, persistent next-meeting/live-call access, wrong-account send prevention, and an always-reachable person context inspector — are missing or fragmented.

## Solution

Deliver the **Obsidian Craft** UI system validated in `spikes/hub-premium-ui/index.html` under [ADR-0025](../../adr/0025-obsidian-craft-surface-system.md):

1. **Obsidian Elevation System, Fonts & Icons (`surface.rs`):** Replace the saturated navy/gold chrome tokens with the neutral obsidian/graphite elevation ladder (`#0A0C0F` → `#111419` → `#14181F` → `#191E27`), hairline RGBA borders, Champagne Gold (`#D4A84B`), desaturated status colors, bundled `Inter` (400/500/600) + `JetBrains Mono` (400/500), and crisp Lucide SVG icons (1.5px stroke).
2. **Inset Workspace Shell & Topbar:** Frame the active workspace as a rounded (`10px`) inset canvas (`#111419`) with a 1px hairline border inside the `#0A0C0F` shell. Topbar holds the xbabel mark + segmented **Context** switcher (`Alle | Arbeit | Privat`), a centered `Ctrl+K` universal command trigger, and a persistent **Live-Meeting / Call Pill** (next meeting countdown + join, or active **Call** timer + mute + hangup). The 52px icon rail keeps the six sections (`1`–`6` shortcuts) with a 2px Champagne Gold active indicator bar.
3. **Multi-Source Chat Triage:** Unified **Conversation** list adds triage filter tabs (`Alle | Ungelesen | @Erwähnt`), inline filter input, 14–15px **Provider** micro-badges anchored to each avatar corner, and `J`/`K` keyboard navigation.
4. **Pro-Stream & Upgraded Composer:** Replace right/left bubbles with a calm left-aligned **Pro-Stream** (max ~880px reading measure) with message grouping, `tabular-nums` timestamps, a 2px Champagne Gold accent line + subtle tint on own messages, crisp `JetBrains Mono` **CodeBlock** cards with copy action, an inline **Babelfish** **DraftProposal** banner, and a composer header strip that always states *"Antworten als `<Account> · <Provider>`"*.
5. **Consistent Right Context Inspector (`Ctrl+.`):** Toggleable 304px right pane alongside any open **Conversation** or **Channel**, showing **Participant** identity/presence, quick actions (**Call**, Calendar, Mail), shared **UnifiedEvent**s, and linked **MailMessage**s.
6. **Whole-Hub Consistency:** Apply the Obsidian Craft elevation, border, typography, and icon tokens across **Today**, Calendar, **Calls**, **DraftProposal** Drafts, and **Settings**.

## User Stories

1. As a user, I want the **Hub** to use neutral obsidian/graphite surfaces with 1px hairline borders and Champagne Gold (`#D4A84B`), so that it feels as calm and crafted as Linear or Zed.
2. As a user, I want the workspace framed as an inset rounded canvas inside the `#0A0C0F` shell, so that navigation chrome and active work have clear depth.
3. As a user, I want `Inter` (Regular, Medium, SemiBold), `JetBrains Mono`, and crisp 1.5px-stroke Lucide SVG icons bundled in the app, so that text, timestamps, code, and icons look sharp on every Linux desktop.
4. As a user, I want a compact segmented **Context** switcher (`Alle | Arbeit | Privat`), a centered `Ctrl+K` universal search bar, and a persistent **Live-Meeting / Call Pill** in the topbar, so that I can jump anywhere or join/control a **Call** from any section.
5. As a user, I want `1`–`6` shortcuts on the icon rail and `J`/`K` navigation plus `Alle / Ungelesen / @Erwähnt` triage tabs in **Chats**, so that I can process messages keyboard-first.
6. As a user, I want subtle **Provider** micro-icons on each avatar corner in the unified **Conversation** list and an explicit *"Antworten als `<Account> · <Provider>`"* strip in the composer, so that multi-source messaging stays clean without risk of replying from the wrong **Account**.
7. As a user, I want open **Conversation**s and **Channel**s rendered as a left-aligned **Pro-Stream** with message grouping, a 2px Champagne Gold left bar on my own messages, and `JetBrains Mono` **CodeBlock** cards, so that long technical discussions stay readable.
8. As a user, I want an inline **Babelfish** **DraftProposal** banner above the composer when a draft exists for the open **Conversation**, so that I can apply or discard drafts without leaving the chat.
9. As a user, I want a toggleable right **Context Inspector** (`Ctrl+.`) next to any **Conversation**, showing the **Participant** profile, shared **UnifiedEvent**s, and linked **MailMessage**s, so that full relationship context is one keystroke away.
10. As a user, I want **Today**, Calendar, **Calls**, Drafts, and **Settings** to share the exact same Obsidian Craft surface, border, and typography roles, so that the entire **Hub** feels like one cohesive product.

## Implementation Decisions

- **Primary visual reference:** `spikes/hub-premium-ui/index.html` (`?theme=obsidian`).
- **Governing ADR:** [ADR-0025](../../adr/0025-obsidian-craft-surface-system.md) (superseding ADR-0017's navy/gold palette and `hub-reference-surfaces`'s bubble layout; keeping ADR-0020's fill-vs-measure policy and ADR-0023's six-section icon rail).
- **GPUI fidelity notes:** All elevation colors, 1px RGBA hairline borders, 10px rounded inset canvas, bundled fonts (`Inter` 400/500/600 + `JetBrains Mono` 400/500), Lucide SVGs, tabular timestamps, hover states, and keyboard shortcuts map 1:1 to GPUI. Where the HTML spike uses CSS `backdrop-filter: blur(...)`, GPUI renders high-opacity dark surfaces (`rgba(15, 18, 24, 0.96)`) with 1px borders and drop shadows; inspector toggle is instant rather than CSS-animated.
- **Automated test seams:**
  - `crates/xbabel-app/src/surface.rs` for all Obsidian Craft color/elevation/border/typography/icon/geometry contracts.
  - `crates/xbabel-app/src/controller/` (`HubController`) for behavioral state: chat triage filter (`Alle / Ungelesen / @Erwähnt`), `J`/`K` selection stepping, composer identity label, inline **DraftProposal** apply/dismiss, persistent topbar **Live-Meeting / Call Pill** state, and right **Context Inspector** toggle & data projection.
- **No schema change, no new secrets, no new provider protocols.** Zero-token Teams rule (ADR-0004 / ADR-0018) and draft-only **Babelfish** rule (ADR-0013) remain unchanged.

## Testing Decisions

- **Surface seam (`surface.rs`):** Assert Obsidian elevation hex values (`#0A0C0F`, `#111419`, `#14181F`, `#191E27`), hairline RGBA border tokens, Champagne Gold (`#D4A84B`) primary-commit discipline, `Inter` 400/500/600 + `JetBrains Mono` font steps, Lucide SVG icon registry, Pro-Stream own-message accent role, and Inset Workspace geometry constants.
- **Hub controller seam (`HubController`):** Assert triage filtering (`Alle`, `Ungelesen`, `@Erwähnt`), `J`/`K` navigation wrapping/bounds, composer *"Antworten als …"* identity string per **Account**/**Provider**, inline **DraftProposal** lookup/apply/dismiss, topbar **Live-Meeting / Call Pill** projection (upcoming meeting vs active **Call**), and **Context Inspector** open/close + linked **MailMessage**/**UnifiedEvent** projection.
- **No GPUI pixel snapshot tests.** Shell renderers consume `surface` and `HubController` directly.

## Out of Scope

- Light theme (deferred to a future pass on the same semantic token roles).
- Skinning **MeetingStage** provider web pages (Teams, Meet, Jitsi).
- Adding or removing top-level rail sections (stays the six ADR-0023 sections).
- Autonomous message sending or call placement by **Babelfish** (stays draft-only).

## Further Notes

- Glossary: **Hub**, **Today**, **Context**, **Conversation**, **Channel**, **Participant**, **Account**, **Provider**, **Call**, **MeetingStage**, **UnifiedEvent**, **CalendarSource**, **MailMessage**, **DraftProposal**, **Babelfish**, **CodeBlock**, **Settings**, **InterfaceLanguage**.
- Spike reference: [spikes/hub-premium-ui/index.html](../../../spikes/hub-premium-ui/index.html).
