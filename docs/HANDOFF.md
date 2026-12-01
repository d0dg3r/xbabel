# xbabel — Cursor Handoff & Current State

## Project Status

- **Repository:** `/home/joe/Development/example-org/xbabel` (`main` branch)
- **Milestone / Feature #1 (`docs/specs/hub-calendar-stage/`):** All 7 vertical-slice tickets (`01`–`07`) implemented and `Status: done`:
  - `01`: GPUI 3-Zone Hub Shell, XDG paths, `SecretStore` (OS keyring + in-memory test double), SQLite + FTS5 cache.
  - `02`: CalDAV / Apple iCloud (`.well-known/caldav` + 401 discovery fallback) & read-only ICS feed sync.
  - `03`: Day / Week / Month / Agenda calendar views, overlap layout columns, conflict detection, Inspector, RSVP, Event Editor (Create / Edit / Repeat RRULE / Multi-target / Jitsi room generator).
  - `04`: Smart-Join routing, isolated Chromium `--app` `MeetingStage` (`--remote-debugging-port` + CDP mute toggle), Active-Stage Bar (`MM:SS` timer, Leave), 5-min Pre-Join Reminder Banner + desktop notification (`notify-rust`).
  - `05`: `Ctrl+K` Command Palette & offline SQLite FTS5 search with scrollable overlay.
  - `06`: Google Calendar OAuth 2.0 Desktop PKCE (loopback `127.0.0.1:0`), CalendarList discovery, Read/Write/RSVP sync, and Google Meet `conferenceData` link generator.
  - `07`: Concurrent Teams Org (`teams.cloud.microsoft`) & Teams Personal (`teams.live.com/v2/`) session launcher with MSAL hydration + `msal.cache.encryption` cookie probe and Outlook/Teams Graph `calendarView` / onlineMeeting / RSVP sync.

## Workspace Crate Map

| Crate | Purpose |
| --- | --- |
| `crates/xbabel-core` | Canonical domain types (`UnifiedEvent`, `ContextKind`, `MeetingPlatform`), Smart-Join link normalization, `CalendarProvider` / `ChatProvider` / `CallProvider` / `PresenceProvider` traits |
| `crates/xbabel-store` | XDG config (`config.toml`), `SecretStore` (`OsKeyringSecretStore` / `InMemorySecretStore`), SQLite + FTS5 cache (`SqliteHubStore`) |
| `crates/xbabel-calendar` | CalDAV, ICS + RRULE expansion, Google Calendar API v3 + PKCE, Outlook Graph `calendarView`, overlap layout & conflict helpers, sync & merge engine |
| `crates/xbabel-stage` | `MeetingStageController`, CDP HTTP/WebSocket client, isolated Chromium `--app` launcher & profile partitioner, pre-join `ReminderScheduler` |
| `crates/xbabel-teams` | `TeamsSessionSpec`, `TeamsSessionManager`, MSAL storage/cookie CDP probes (zero tokens on plain disk) |
| `crates/xbabel-app` | `HubController` (`src/controller.rs`) & GPUI desktop shell (`src/main.rs`) |

## Daily Commands & Runtime Paths

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo run -p xbabel-app -- --check
cargo run -p xbabel-app
```

Local runtime state (outside git):
- Config: `~/.config/xbabel/config.toml`
- SQLite DB: `~/.local/share/xbabel/hub.sqlite`
- Browser profiles: `~/.local/share/xbabel/profiles/`

## Feature #1 Code Review Tracker

Status of findings from the two-axis review (`Standards` + `Spec`):

### Polish Pass Items (Active)
- [ ] **Google & Outlook/Teams remote RSVP (`controller.rs`):** Remove `CalDav`-only filter in `HubController::rsvp_selected_event` so `GoogleCalendar` and `OutlookTeams` dispatch via `rsvp_on_source`.
- [ ] **Primary writable source in `update_event` (`controller.rs`):** Target only the primary writable source instead of applying a single `remote_href` across all `source_ids`.
- [ ] **Per-Context Quiet Hours + Settings UI (`config.rs`, `reminders.rs`, `controller.rs`, `main.rs`):** Support both `work_quiet_hours` and `personal_quiet_hours`, plus UI controls in Settings for default calendars per context, quiet hours, and Jitsi domain.
- [ ] **Glossary terminology cleanup (`xbabel-teams`, `xbabel-calendar/tests`):** Rename `TeamsLoginState` -> `TeamsSessionState` and `*_connector.rs` -> `*_provider.rs`.
- [ ] **Delete old prototype spike branches** (`spike/wayland-stage`, `spike/teams-dual-session`; code stays in `spikes/` or git history if needed).

### Larger Architectural Follow-Ups (Next Refactor / Feature #2)
- [ ] **Enforce ADR-0005 crate boundaries:** Unify `CalendarSourceConfig`/provider dispatch behind `xbabel_core::CalendarProvider` and decouple `xbabel-teams` from `xbabel-stage` internals + `xbabel-calendar` from `xbabel-store`.
- [ ] **Platform trait boundaries (ADR-0002):** Move `xdg-open` and browser/process spawning behind platform traits.
- [ ] **Split `controller.rs` & `main.rs`:** Extract focused modules for Calendar CRUD/views, Settings/Onboarding, Stage/Reminders, and Command Palette.
- [ ] **CalDAV `RECURRENCE-ID` single-instance edits (`ics.rs`, `controller.rs`):** Emit `RECURRENCE-ID` when editing a single occurrence instead of overwriting the recurring master `VEVENT`.
- [ ] **Teams Chromium profile-lock coordination & CDP-to-Graph token bridge:** Coordinate active Chromium instances per partition (`TeamsSessionManager` vs `ChromiumStageController`) and acquire runtime Graph tokens from the active Teams WebView session (still zero tokens on plain disk) so live Outlook/Teams `calendarView` sync populates without external token injection.

## Recommended Next Features (Roadmap)

1. **Feature #2 — Teams Chat & Calls (Milestone 1 completion):** Activate *Chats* and *Calls* in the left rail backed by dual Teams sessions, `ChatProvider`, `CallProvider`, and `PresenceProvider` (start with `/domain-modeling` + `/grill-me` -> `docs/specs/teams-chat-calls/`).
2. **Milestone 2 — Telephony & Focus:** Native SIP/VoIP, system tray, global hotkeys.
