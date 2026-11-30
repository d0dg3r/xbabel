# Feature Spec: Hub Shell, Unified Calendar & Smart-Join MeetingStage

**Status:** ready-for-agent

## Problem Statement

Users split their daily schedule and meetings across corporate Microsoft Teams/Outlook tenants, personal Microsoft accounts, Google Calendar, Apple iCloud/Nextcloud CalDAV, and ad-hoc ICS feeds, while joining calls on Teams, Jitsi, Google Meet, Zoom, Nextcloud Talk, and BigBlueButton. Switching between separate apps, browser profiles, and calendar tabs causes missed context, duplicate meeting entries, wrong-account joins, and noisy work alerts outside work hours.

## Solution

Deliver the core **Hub** shell in GPUI with a unified Read/Write calendar, local SQLite + FTS5 cache, multi-**Context** filtering (**Work**, **Personal**, **All**), and one-click Smart-Join into an isolated Chromium **`MeetingStage`**. All four **`CalendarSource`** families (CalDAV/iCloud, ICS, Google Calendar, and Outlook/Teams) are integrated behind uniform contracts, merged into deduplicated **`UnifiedEvent`**s, and configured through an in-app onboarding dialog backed by the OS keyring and zero-disk Teams browser **`Session`**s.

## User Stories

1. As a user, I want the **Hub** to open in a 3-zone GPUI layout (left rail with logo, **Context** switcher, and section navigation; central calendar workspace; right inspector panel), so that navigation, schedule, and event actions stay visible together.
2. As a user, I want the **Hub** to render cached **`UnifiedEvent`**s immediately from SQLite on startup, so that my schedule is readable offline and before network sync finishes.
3. As a user, I want to filter the **Hub** by **Context** (**All**, **Work**, **Personal**), so that I can focus on either work or personal commitments with one click.
4. As a user, I want to switch between Day, Week (default), Month, and Agenda views using toolbar controls or number keys `1`–`4`, so that I can inspect both dense grids and chronological lists.
5. As a user, I want overlapping **`UnifiedEvent`**s rendered side-by-side in columns with a conflict indicator in the inspector, so that double-bookings are immediately obvious.
6. As a user, I want timed events stored in UTC and displayed in my local timezone while all-day events use date-only calendar dates, so that all-day events never shift across days.
7. As a user, I want matching events from multiple **`CalendarSource`**s merged into a single **`UnifiedEvent`** via iCal UID or normalized join URL, so that cross-invited meetings appear once with clear source badges.
8. As a user, I want recurring events (`RRULE`) expanded across the active sync window (-30 to +90 days) and to edit or RSVP to single instances, so that recurring team meetings behave reliably.
9. As a user, I want to configure **Account**s and toggle/color-code their individual **`CalendarSource`**s in a graphical onboarding dialog, so that I do not have to hand-edit config files.
10. As a user, I want CalDAV presets for Apple iCloud (with app-specific password guidance), Nextcloud, and custom CalDAV (`.well-known/caldav` autodiscovery), plus read-only ICS feeds, so that self-hosted and Apple calendars connect in seconds.
11. As a user, I want to connect Google Calendar via OAuth Desktop PKCE with refresh tokens stored in the OS keyring, so that Google schedules sync securely.
12. As a user, I want to connect both Microsoft Teams Org and Teams Personal **Account**s concurrently using isolated browser **`Session`**s with zero tokens stored on plain disk, so that work and personal Outlook/Teams calendars run side-by-side without admin consent.
13. As a user, I want a background sync every 5 minutes plus a manual refresh action covering -30 to +90 days, so that my unified calendar stays up to date automatically.
14. As a user, I want to create, edit, and RSVP to events optimistically—writing new events to the active **Context**'s default writable **`CalendarSource`** (with optional extra target calendars) and updates/RSVPs to the primary writable source—so that changes feel instant while surfacing remote sync errors if offline.
15. As a user, I want read-only **`CalendarSource`**s (such as ICS feeds) clearly marked non-editable, so that I never attempt invalid writes.
16. As a user, I want a meeting-link generator dropdown when creating an event (None, Jitsi on a configurable domain, Google Meet via `conferenceData`, Teams meeting via Teams **Session**, or custom URL), so that scheduling an online call takes one click.
17. As a user, I want Smart-Join to detect Teams, Google Meet, Jitsi, Zoom, Nextcloud Talk, BigBlueButton, and SIP links on **`UnifiedEvent`**s, so that every meeting shows a direct Join button.
18. As a user, I want clicking Join to launch or focus an isolated Chromium **`MeetingStage`** in the event **Context**'s partition alongside an in-Hub active-stage bar (title, elapsed timer, CDP mute toggle, leave), so that meetings feel integrated and isolated on Linux/Wayland.
19. As a user, I want a 5-minute pre-join banner and desktop notification before upcoming meetings that respects per-**Context** quiet hours, so that I am reminded on time without after-hours work noise.
20. As a user, I want a `Ctrl+K` command palette powered by SQLite FTS5 to search all **`UnifiedEvent`**s offline and trigger quick actions (New Event, Join Next Meeting, Switch **Context**, Sync Now), so that I can drive the **Hub** from the keyboard.

## Implementation Decisions

- **Workspace & Crates**: `xbabel-core` holds domain models, capability contracts, and Smart-Join URL detection; `xbabel-store` owns XDG paths, `config.toml` serialization, the `SecretStore` OS-keyring seam, and SQLite + FTS5 persistence; `xbabel-calendar` owns CalDAV/ICS/Google/Outlook connectors, RRULE expansion, and `UnifiedEvent` merging; `xbabel-teams` owns concurrent isolated Teams Org (`teams.cloud.microsoft`) and Personal (`teams.live.com/v2/`) **`Session`** management (informed by Spike B); `xbabel-stage` owns the isolated CDP-controlled Chromium **`MeetingStage`** controller (informed by Spike A); `xbabel-app` owns the headless `HubController` state coordinator and GPUI 3-zone UI.
- **Configuration & Secrets**: Non-secret configuration (accounts, **Context** assignments, default calendars per **Context**, quiet hours, Jitsi domain, **`CalendarSource`** visibility and colors) lives in XDG config (`config.toml`). Passwords and OAuth tokens live in the native OS keyring via `SecretStore`; Microsoft Teams **`Session`**s keep zero tokens on plain disk and rely on isolated browser profile partitions plus `msal.cache.encryption` cookie handling.
- **SQLite Cache & FTS5**: Local SQLite stores normalized **`UnifiedEvent`**s (UTC epoch timestamps for timed events, ISO dates for all-day events) and maintains an FTS5 virtual table updated on every upsert for instant `Ctrl+K` prefix search.
- **Hybrid Stage Routing (Milestone 1 Transition)**: Per ADR-0003, Jitsi, Google Meet, Zoom, Nextcloud Talk, and BigBlueButton route to the isolated Chromium **`MeetingStage`**. During Feature #1 (before native Teams calling lands), Teams join URLs also open in the **`MeetingStage`** using the matching Teams **`Account`** partition.
- **CDP & MSAL Guardrails (from Spikes A & B)**: CDP HTTP `/json/list` readers must read strictly by `Content-Length` rather than waiting for EOF on keep-alive sockets; Teams session readiness checks must verify MSAL hydration (`msal` storage keys and `msal.cache.encryption` cookie presence) rather than URL arrival alone.

## Testing Decisions

Tests target public module seams without reaching into private internals or requiring live external accounts/GUI windows:

1. **Store & Calendar Seam**: `xbabel-store` tested against real in-memory/temp SQLite + FTS5 (`upsert_unified_event`, range queries, FTS5 search, `config.toml` round-trip, `InMemorySecretStore`); `xbabel-calendar` tested against controlled XML/ICS/JSON payloads and loopback HTTP servers for CalDAV, Google, Outlook, RRULE expansion, UTC/`NaiveDate` invariants, and `UnifiedEvent` deduplication.
2. **Stage & Session Seam**: `xbabel-stage` and `xbabel-teams` tested against local loopback TCP/WebSocket test servers verifying HTTP `Content-Length` keep-alive handling, MSAL hydration readiness states, CDP navigate/mute commands, and clean child-process teardown.
3. **Headless HubController Seam**: `xbabel-app` tested deterministically through `HubController` (booting from cache, **Context** filtering, view switching, overlap column layout, conflict detection, default/primary source write routing, `Ctrl+K` ranking, and quiet-hour notification gating).

## Out of Scope

- Microsoft Teams chat inbox, channels, and native Rust WebRTC calling (Milestone 1 Feature #2 / Milestone 2).
- Native SIP/VoIP calling, system tray, and global OS-wide hotkeys (Milestone 2).
- Slack, Matrix, and out-of-process JSON-RPC/IPC plugins (Milestone 3).
- Local MCP server and opt-in Babelfish translation/LLM summaries (Milestone 4).
- Email clients, consumer messengers (WhatsApp, Telegram, Signal, iMessage), and Discord (ADR-0001).

## Further Notes

- Prototype Spike A (`spike/wayland-stage`) and Spike B (`spike/teams-dual-session`) validated the Wayland Chromium `MeetingStage` and concurrent Org + Personal Teams v2 MSAL session architecture recorded in ADR-0003 and ADR-0004.
