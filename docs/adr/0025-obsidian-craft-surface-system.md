# Obsidian Craft Surface System, Inset Workspace, and Pro-Stream Chats

The **Hub** adopts the **Obsidian Craft** visual system validated in `spikes/hub-premium-ui`. Neutral obsidian/graphite elevation steps (`#0A0C0F` → `#111419` → `#14181F` → `#191E27`) with 1px hairline borders (`rgba(255, 255, 255, 0.055)` / `0.09`) and refined Champagne Gold (`#D4A84B`) replace the saturated navy (`#091024`), saturated card blue (`#16244C`), and bright yellow-gold (`#F5C542`) from [ADR-0017](0017-hub-surface-system.md). The shell adopts an **Inset Workspace** layout (deepest obsidian frame around a rounded 10px workspace canvas), **Conversation** and **Channel** views switch from left/right chat bubbles to a left-aligned **Pro-Stream** with a 2px Champagne Gold accent bar for own messages, and typography adds `Inter` Medium (500) plus `JetBrains Mono` alongside a unified Lucide SVG icon set (1.5px stroke).

## Considered Options

- **Keep Navy + Gold from ADR-0017 and polish spacing only:** rejected. Saturated navy (`#091024`) and royal-blue cards (`#16244C`) still read as a dashboard prototype rather than a calm Linear/Zed/Raycast-grade communication tool.
- **Neutral Obsidian with Indigo accent (`#6E85F7`):** considered in `spikes/hub-premium-ui?theme=indigo` and rejected as default. Champagne Gold (`#D4A84B`) retains the **Hub**'s own brand identity while reading refined on graphite.
- **Keep right/left chat bubbles from `hub-reference-surfaces`:** rejected. A left-aligned **Pro-Stream** with message grouping, `tabular-nums` timestamps, and a 2px Champagne Gold accent bar on own messages is calmer for long work **Conversation**s and uses the 880–920px reading measure cleanly.
- **Ship Light + Dark themes simultaneously:** deferred. Dark-first Obsidian Craft keeps the initial redesign focused; light mode remains a future extension on the same semantic token roles.
- **Leave GPUI for a web shell:** rejected. [ADR-0002](0002-rust-gpui-greenfield-and-linux-first.md) stays in force. GPUI renders hex elevation ladders, 1px RGBA hairlines, rounded inset workspaces, custom fonts, and vector SVGs natively at 120fps. Where CSS prototypes use `backdrop-filter: blur`, GPUI uses high-opacity dark surfaces (`rgba(15, 18, 24, 0.96)`) with crisp 1px borders and drop shadows.

## Consequences

- **Supersedes ADR-0017's color palette** (`Navy`, `Card`, `FilledGold`, `QuietGoldTint`) and **supersedes `hub-reference-surfaces`'s right/left bubble geometry**. Keeps ADR-0017's single-filled-primary-action discipline, ADR-0020's fill-vs-measure policy and hard minimum window, and [ADR-0023](0023-icon-rail.md)'s six-section icon rail.
- **Elevation ladder & chrome tokens** live in one seam (`crates/xbabel-app/src/surface.rs`):
  - `ShellCanvas` `#0A0C0F` (topbar + 52px icon rail)
  - `Workspace` `#111419` (inset workspace, 10px radius, 1px hairline border)
  - `Panel` `#14181F` (conversation list, calendar sidebar, context inspector)
  - `Elevated` `#191E27` (composer, cards, popover, code header)
  - `Hover` `#1E2430`, `Active` `#242B38`, `Input` `#0E1116`, `CodeBody` `#0D1015`
  - `BorderSubtle` `rgba(255,255,255,0.055)`, `BorderDefault` `rgba(255,255,255,0.09)`, `BorderStrong` `rgba(255,255,255,0.16)`
  - `TextPrimary` `#F3F5F8`, `TextSecondary` `#9BA3B0`, `TextMuted` `#636B78`
  - `Champagne` `#D4A84B` (hover `#E0B65B`, tint `rgba(212,168,75,0.13)`, subtle wash `rgba(212,168,75,0.045)`, border `rgba(212,168,75,0.30)`)
  - Desaturated status roles: `Online` `#3FB97C`, `Away` `#E09F3E`, `Busy` `#E05D5D`, `Offline` `#58606E`.
- **Bundled assets:** `Inter-Regular.ttf`, `Inter-Medium.ttf`, `Inter-SemiBold.ttf`, `JetBrainsMono-Regular.ttf`, `JetBrainsMono-Medium.ttf`, and Lucide SVG icons (ISC license) ship inside `assets/`.
- **Multi-source clarity:** Unified inbox rows display a 14–15px **Provider** micro-icon anchored to the avatar corner; the composer always shows an explicit *"Antworten als `<Account> · <Provider>`"* identity strip so the user never replies from the wrong **Account**.
- **Consistent workflows across the Hub:** Topbar houses the segmented **Context** switcher (`Alle | Arbeit | Privat`), centered `Ctrl+K` universal command bar, and persistent **Live-Meeting / Call Pill**; **Chats** gains keyboard triage (`J`/`K`, `Alle | Ungelesen | @Erwähnt`), inline **DraftProposal** banner, and a toggleable right **Context Inspector** (`Ctrl+.`) showing **Participant** details, linked **MailMessage**s, and shared **UnifiedEvent**s.
- **MeetingStage** provider web pages remain unskinned.
- **Terminology note:** "Inset Workspace" names the GPUI canvas framing pattern only (not a [GLOSSARY.md](../../GLOSSARY.md) **Context**).
