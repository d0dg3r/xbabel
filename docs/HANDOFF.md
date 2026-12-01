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

### Polish Pass Items (Done)
- [x] **Google & Outlook/Teams remote RSVP (`controller.rs`):** Remove `CalDav`-only filter in `HubController::rsvp_selected_event` so `GoogleCalendar` and `OutlookTeams` dispatch via `rsvp_on_source`.
- [x] **Primary writable source in `update_event` (`controller.rs`):** Target only the primary writable source instead of applying a single `remote_href` across all `source_ids`.
- [x] **Per-Context Quiet Hours + Settings UI (`config.rs`, `reminders.rs`, `controller.rs`, `main.rs`):** Support both `work_quiet_hours` and `personal_quiet_hours`, plus UI controls in Settings for default calendars per context, quiet hours, and Jitsi domain.
- [x] **Glossary terminology cleanup (`xbabel-teams`, `xbabel-calendar/tests`):** Rename `TeamsLoginState` -> `TeamsSessionState` and `*_connector.rs` -> `*_provider.rs`.
- [x] **Delete old prototype spike branches** (`spike/wayland-stage`, `spike/teams-dual-session`; code stays in `spikes/` or git history if needed).

### Larger Architectural Follow-Ups (Next Refactor / Feature #2)
- [x] **Enforce ADR-0005 crate boundaries:** `xbabel-calendar` and `xbabel-teams` depend on `xbabel-core` for this boundary, not on each other's crates. `CalendarSourceConfig`, `SecretStore`, `InMemorySecretStore`, the CDP client, and `stage_partition_name` / `stage_profile_dir` live in `xbabel-core`. Sync reads go through `CalendarProvider`; cache writes go through `EventCache` (`HubStoreEventCache` adapts SQLite). OS keyring stays in `xbabel-store`. Write and RSVP still branch on `CalendarSourceKind`.
- [x] **Platform trait boundaries (ADR-0002):** `UrlOpener` (`XdgUrlOpener`) opens OAuth URLs. `ProcessSpawner` (`OsProcessSpawner`) starts Chromium for MeetingStage and Teams. Tests use `RecordingUrlOpener` / `RecordingProcessSpawner` and do not launch a browser.
- [x] **Split `controller.rs` & `main.rs`:** `HubController` lives in `controller/{calendar,settings,stage,palette}.rs`. The GPUI shell is split into `ui_calendar.rs`, `ui_settings.rs`, `ui_stage.rs`, and `ui_palette.rs`.
- [x] **CalDAV `RECURRENCE-ID` single-instance edits (`ics.rs`, `controller.rs`):** An occurrence id `uid#epoch` becomes a master UID plus `RECURRENCE-ID`. The exception is PUT to its own href, so the recurring master `VEVENT` stays in place. Series edits still send `RRULE`.
- [x] **Teams Chromium profile-lock coordination & CDP-to-Graph token bridge:** `ChromiumProfileLock` is shared by `TeamsSessionManager` and `ChromiumStageController`. A second launch of the same partition fails. `read_graph_access_token` reads a runtime Graph token over CDP and `install_runtime_graph_token` stores it under `outlook:graph:<account>` in `SecretStore` (keyring or the in-memory double), not in a file.

## Recommended Next Features (Roadmap)

1. **Feature #2 — Teams Chat & Calls (Milestone 1 completion):** Tickets `01`–`05` are done, and the code-review findings on borrow, call controls, send, errors, and presence are closed. A Teams meeting join navigates the already running Chromium for that Account and leave sends it back to the Teams client. Chats has a text field. Call buttons follow ringing versus connected, and the banner stays up during quiet hours. Live list, send, and call control still go through CDP `Runtime.evaluate`. Spike C found `window.xbabel` missing on a signed-in page. Spec: `docs/specs/teams-page-bridge/spec.md`. Ticket `01` installs the list and presence bridge. Ticket `02` opens the thread in the Teams page, reads the visible plain-text lines, sends through `createMessage`, and marks the row read. An empty page list does not wipe the cached inbox. Call actions are ticket `03` and are not in the page yet. The meeting navigation itself does not need the script.
2. **Feature #3 — Person, address books & mail-on-participant:** Spec ready at [`docs/specs/person-mail/spec.md`](specs/person-mail/spec.md) (`ready-for-agent`). From a **Conversation**, **Call**, or **MeetingStage** **Participant**, open that **Person**'s linked **MailMessage** history. **AddressBookSource**s sync and merge into **Person** (email key only); **MailSource**s (Graph + Google first) feed person-centric history — no Mail rail / full client in v1 (ADR-0007). Next: `/to-tickets` for vertical slices under `docs/specs/person-mail/issues/`.
3. **Milestone 2 — Telephony & Focus:** Native SIP/VoIP, system tray, global hotkeys (after Feature #3).
