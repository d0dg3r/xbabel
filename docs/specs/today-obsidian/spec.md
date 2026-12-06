# Feature Spec: Today Obsidian Executive Briefing (Variante A)

**Status:** ready-for-agent

## Problem Statement

The **Today** section in the **Hub** currently looks like an alpha scaffold compared to the upgraded Obsidian Craft surfaces: the header shows only the word `"Heute"` without the date or quick actions, the hero slot renders a rigid 88px box even when empty, agenda rows do not distinguish past/current/upcoming events or joinable meetings, the unread column nests identical panel backgrounds without a column header or avatars, and empty states are plain unstyled text.

## Solution

Upgrade **Today** to the approved **Variante A (Executive Briefing)** Obsidian Craft layout while keeping the ADR-0014 two-column structure (**left:** Hero slot above Agenda / inline Inspector; **right:** Unread **Conversation**s + Babelfish **DraftProposal**s) and existing data sources (RSS/News feeds are intentionally deferred to a separate follow-up spec):

1. **Executive Day Header & Icons:** Bundle `check.svg`, `arrow-left.svg`, `external-link.svg`, and `plus.svg` in `assets/icons/lucide/` (`LucideIcon` in `surface.rs`). Render a single Obsidian day header with the localized title (`Heute` / `Today`), localized formatted date (e.g. `Sonntag, 6. Dezember` / `Sunday, December 6`), compact summary chips (scheduled events count, total unread count), and a Champagne-tint `+ Termin` / `+ Event` button that opens the existing **Calendar** editor.
2. **Four-State Hero Slot:**
   - **Next / running meeting:** Elevated Obsidian hero card with Champagne border/wash, relative countdown or remaining-time pill, platform pill, and Champagne `Beitreten` / `Join` CTA with `LucideIcon::Video`.
   - **Live Call:** Emerald live border/wash, live status pill, and Lucide icon controls (`Mic`/`MicOff`, return to **Call**, red `PhoneOff` hang up).
   - **Active MeetingStage:** Emerald live pill, platform badge, and red Leave button.
   - **Empty:** Compact ~44px calm single-row status strip with `LucideIcon::Check` so the agenda rises immediately.
3. **Temporal Agenda & Inline Inspector:** Classify agenda rows into `Past`, `Now`, and `Upcoming` on `TodayAgendaRow`: dim past events (remaining clickable), highlight `Now` events with a Champagne accent border/wash and `Jetzt` / `Now` badge, show a compact platform/video pill on joinable events, and add hover elevation. Render a calm centered icon empty state when the day is free, and polish the inline inspector with `LucideIcon::ArrowLeft`, segmented RSVP pills, and a Champagne Join CTA.
4. **Unread Column & Drafts Polish:** Give the right-hand Unread panel a header (`LucideIcon::MessageSquare` + title + Champagne unread total pill), separate `#14181F` (`Panel`) from `#191E27` (`Elevated`) interactive rows with hover states, circular monogram avatars with provider micro-badges, Champagne per-**Conversation** count pills, a calm centered icon empty state, and a polished Babelfish **DraftProposal** card with `LucideIcon::Sparkles`.
5. **Quick Links Panel (Persisted Web Bookmarks):** Add a compact **Quick Links** card in the right column (below Unread & Drafts) where users can save, open, and remove website links (`QuickLinkConfig` persisted in `HubConfig`, filtered by active `Work` / `Personal` / `All` context). Clicking a link opens it via `UrlOpener` (`XdgUrlOpener`); clicking `+` toggles a compact inline form (Label + URL with automatic `https://` normalization and `http`/`https` validation); hovering a link reveals a compact `×` remove button.

## Out of Scope (Wave 2)

- RSS / News feed aggregation, feed settings, and read-state persistence (deferred to a dedicated follow-up spec).

## Tickets

- [01: Today Icons & Executive Day Header](issues/01-today-header-and-icons.md)
- [02: Today Four-State Obsidian Hero Slot](issues/02-today-hero-slot-states.md)
- [03: Today Temporal Agenda & Inline Inspector](issues/03-today-agenda-temporal-and-inspector.md)
- [04: Today Unread Column, Avatars & Drafts Polish](issues/04-today-unread-drafts-and-empty-states.md)
- [05: Today Quick Links Panel & Config Persistence](issues/05-today-quick-links.md)
