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
| `crates/xbabel-core` | Canonical domain types (`UnifiedEvent`, `Person`, `MailMessage`, …), Smart-Join, provider traits incl. `AddressBookProvider` / `MailProvider`, `PersonMailIndex` |
| `crates/xbabel-store` | XDG config (`config.toml`), `SecretStore` (`OsKeyringSecretStore` / `InMemorySecretStore`), SQLite + FTS5 cache (`SqliteHubStore`) |
| `crates/xbabel-calendar` | CalDAV, ICS + RRULE expansion, Google Calendar API v3 + PKCE, Outlook Graph `calendarView`, overlap layout & conflict helpers, sync & merge engine |
| `crates/xbabel-mail` | Graph contacts/mail, Google People/Gmail, IMAP **MailSource** (fake + live TLS), CardDAV **AddressBookSource** (fake + live REPORT/`parse_vcard`), person/mail sync orchestration |
| `crates/xbabel-sip` | SIP softphone seam (`FakeSipRegistrar`, secret keys); live `rvoip-sip` in later telephony tickets (ADR-0008) |
| `crates/xbabel-matrix` | Matrix `ChatProvider` (`FakeMatrixChatProvider` + live `MatrixLiveChatProvider` / `matrix-sdk`) (ADR-0009) |
| `crates/xbabel-slack` | Slack `ChatProvider` (`FakeSlackChatProvider` + live `SlackHttpChatProvider` + OAuth PKCE) (ADR-0011) |
| `crates/xbabel-plugin` | Out-of-process chat plugin host (`FakePluginTransport`, `StdioPluginTransport` / `spawn_stdio_transport`, `IpcChatProvider`) (ADR-0010) |
| `crates/xbabel-stage` | `MeetingStageController`, CDP HTTP/WebSocket client, isolated Chromium `--app` launcher & profile partitioner, pre-join `ReminderScheduler` |
| `crates/xbabel-teams` | `TeamsSessionSpec`, `TeamsSessionManager`, MSAL storage/cookie CDP probes (zero tokens on plain disk) |
| `crates/xbabel-babelfish` | `BabelfishLlm` + `FakeBabelfishLlm` + `OllamaHttpLlm`, summary/translate → `DraftStore` (ADR-0013; MCP stdio) |
| `crates/xbabel-app` | `HubController` modules & GPUI desktop shell (`src/main.rs`); `--mcp` headless |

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

1. **Feature #2 — Teams Chat & Calls (Milestone 1 completion):** Chat/call Hub tickets and page-bridge `01`–`03` are `done`. The page bridge installs `window.xbabel` for list, presence, thread send/read, and Org call controls (place/answer/reject/mute/hangup) against the signed-in Teams **Session**. Spec: `docs/specs/teams-page-bridge/spec.md`.
2. **Feature #3 — Person, address books & mail-on-participant:** Spec + tickets `01`–`07` under [`docs/specs/person-mail/`](specs/person-mail/spec.md) are `done`. `PersonMailIndex` + Graph/Google/IMAP/CardDAV sync live in `xbabel-mail` (fake + live REPORT/`parse_vcard`); Hub Settings can add IMAP **MailSource** and CardDAV **AddressBookSource** (password in keyring); person sheet opens from Chats («Mails»). No Mail rail / full client (ADR-0007).
3. **Milestone 2 — Telephony & Focus:** Spec + tickets `01`–`05` under [`telephony-focus`](specs/telephony-focus/spec.md) are `done` (Hub seams + fakes; live StatusNotifier/OS hotkeys/rvoip media still polish).
4. **More work chats — Matrix:** Spike E + [ADR-0009](adr/0009-matrix-chat-provider.md) + spec [`work-chats-matrix`](specs/work-chats-matrix/spec.md) tickets `01`–`06` **done** (`xbabel-matrix` fake + live `MatrixLiveChatProvider` / `matrix-sdk`, unified inbox, Settings).
5. **IPC Chat Plugin Host:** [ADR-0010](adr/0010-ipc-chat-plugin-host.md) + [`ipc-chat-plugins`](specs/ipc-chat-plugins/spec.md) tickets `01`–`05` **done** (`xbabel-plugin` fake + stdio NDJSON spawn, Hub/Settings).
6. **Work chats — Slack:** Grill + Spike F + [ADR-0011](adr/0011-slack-chat-provider.md) + [`work-chats-slack`](specs/work-chats-slack/spec.md) tickets `01`–`07` **done** (Hub seams, live `SlackHttpChatProvider`, Settings paste + OAuth loopback PKCE).
7. **Nextcloud Talk / BBB:** Grill + Spike G + [ADR-0012](adr/0012-nextcloud-talk-chat-provider.md) + [`work-chats-nextcloud-talk`](specs/work-chats-nextcloud-talk/spec.md) tickets `01`–`07` **done** (in-tree `xbabel-talk`, live OCS, boot re-attach, Talk Stage partition; BBB Stage-only). **On `main`.**
8. **Babelfish:** Grill + Spike H + [ADR-0013](adr/0013-babelfish-draft-only-mcp.md) + spec [`babelfish-draft-mcp`](specs/babelfish-draft-mcp/spec.md) tickets `01`–`08` **done** (`xbabel-babelfish`, `--mcp`, Entwürfe, Accept prefill, Summary/Translate, OllamaHttpLlm). **On `main`.**
9. **Today:** Grill + prototype variant A + [ADR-0014](adr/0014-today-landing-section.md) + spec [`today`](specs/today/spec.md) **done** on `main`. Tickets `01`–`06` are done. Layout: slot above the local-day agenda, unread column on the right.
10. **Teams Session without a window:** [ADR-0015](adr/0015-teams-session-without-a-window.md) + spec [`teams-session-without-a-window`](specs/teams-session-without-a-window/spec.md) **done** on `main`. Tickets `01`–`04` are done. The interactive Hub starts one headless Chromium **Session** per Teams **Account**; the window is for sign-in, a **Call**, or a borrowed **MeetingStage**.
11. **Hub Settings:** [ADR-0016](adr/0016-passphrase-sealed-hub-backup.md) + spec [`hub-settings`](specs/hub-settings/spec.md) **done** on `main`. Tickets `01`–`09` are done. Four Settings areas, one **InterfaceLanguage**, and a passphrase-sealed **HubBackup**.
12. **Hub surface:** [ADR-0017](adr/0017-hub-surface-system.md) + spec [`hub-surface-system`](specs/hub-surface-system/spec.md) **ready-for-agent**. Tickets `01`–`07` under [`issues`](specs/hub-surface-system/issues/). Frontier: `01`. Shared shell only. Calendar grid, chat thread, and Settings forms stay a later pass.
