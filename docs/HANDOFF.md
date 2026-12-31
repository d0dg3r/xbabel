# xbabel — Cursor Handoff & Current State

> **Live seams:** use [`docs/specs/README.md`](specs/README.md) and the active feature’s `spec.md` / `issues/`. This file is milestone notes and a crate map; it may lag the current branch.

## Project Status

- **Repository:** this checkout (`xbabel/`, the repository root)
- **Integration branch:** `main`. ADR-0018 + spec [`teams-library-provider`](specs/teams-library-provider/spec.md) tickets `01`–`14` **done**. ADR-0017 + [`hub-surface-system`](specs/hub-surface-system/spec.md) tickets `01`–`07` **done**. ADR-0016 + [`hub-settings`](specs/hub-settings/spec.md) tickets `01`–`09` **done**.
- **Feature #1 (`hub-calendar-stage/`):** Tickets `01`–`07` done on `main` (Hub shell, calendars, Smart-Join `MeetingStage`, Teams dual session launcher + Graph calendar).

## Workspace Crate Map

| Crate | Purpose |
| --- | --- |
| `crates/xbabel-core` | Canonical domain types (`UnifiedEvent`, `Person`, `MailMessage`, `Call`, `Channel`, …), Smart-Join, provider traits (`ChatProvider` / `CallProvider` / `PresenceProvider`, …) |
| `crates/xbabel-store` | XDG config (`config.toml`), `SecretStore`, SQLite + FTS5 cache |
| `crates/xbabel-calendar` | CalDAV, ICS + RRULE, Google Calendar + PKCE, Outlook Graph, layout & sync |
| `crates/xbabel-mail` | Graph/Google/IMAP/CardDAV person & mail sync |
| `crates/xbabel-sip` | SIP softphone seam (ADR-0008) |
| `crates/xbabel-matrix` | Matrix `ChatProvider` (ADR-0009) |
| `crates/xbabel-slack` | Slack `ChatProvider` (ADR-0011) |
| `crates/xbabel-plugin` | Out-of-process chat plugin host (ADR-0010) |
| `crates/xbabel-talk` | Nextcloud Talk / BBB (ADR-0012) |
| `crates/xbabel-stage` | `MeetingStageController`, CDP, Chromium `--app` partitions |
| `crates/xbabel-teams` | Library Sessions (`session`/`chatsvc`/`calling` pin), Org/Personal Provider, Call media; page-bridge fixtures quarantined (ADR-0018) |
| `crates/xbabel-babelfish` | Draft-only LLM / MCP (ADR-0013) |
| `crates/xbabel-app` | `HubController` + GPUI shell; `--mcp` / `--check` |

## Daily Commands & Runtime Paths

```bash
./scripts/check-agent-guardrails.sh
./scripts/quality-gate.sh
# or:
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo run -p xbabel-app --locked -- --check
cargo run -p xbabel-app
```

Optional local hook: `git config core.hooksPath .githooks` (runs guardrails only).

Parallel implement-spec worktrees: `eval "$(./scripts/worktree-prep.sh)"` (sets `CARGO_TARGET_DIR` to `target-shared/<branch>`). Discard `Cargo.lock` path-dep noise; never commit it from a ticket worktree.

Local runtime state (outside git):
- Config: `~/.config/xbabel/config.toml`
- SQLite DB: `~/.local/share/xbabel/hub.sqlite`
- Browser profiles: `~/.local/share/xbabel/profiles/`

## Roadmap (high level)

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
2. **Feature #3 — Person, address books & mail-on-participant:** Spec + tickets `01`–`07` under [`docs/specs/person-mail/`](specs/person-mail/spec.md) are `done`. `PersonMailIndex` + Graph/Google/IMAP/CardDAV sync live in `xbabel-mail` (fake + live REPORT/`parse_vcard`); Hub Settings can add IMAP **MailSource** and CardDAV **AddressBookSource** (password in keyring); person sheet opens from Chats («Mails»). No Mail rail / full client (shipped slice; ADR-0040).
3. **Milestone 2 — Telephony & Focus:** Spec + tickets `01`–`05` under [`telephony-focus`](specs/telephony-focus/spec.md) are `done` (Hub seams + fakes; live StatusNotifier/OS hotkeys/rvoip media still polish).
4. **More work chats — Matrix:** Spike E + [ADR-0009](adr/0009-matrix-chat-provider.md) + spec [`work-chats-matrix`](specs/work-chats-matrix/spec.md) tickets `01`–`06` **done** (`xbabel-matrix` fake + live `MatrixLiveChatProvider` / `matrix-sdk`, unified inbox, Settings).
5. **IPC Chat Plugin Host:** [ADR-0010](adr/0010-ipc-chat-plugin-host.md) + [`ipc-chat-plugins`](specs/ipc-chat-plugins/spec.md) tickets `01`–`05` **done** (`xbabel-plugin` fake + stdio NDJSON spawn, Hub/Settings).
6. **Work chats — Slack:** Grill + Spike F + [ADR-0011](adr/0011-slack-chat-provider.md) + [`work-chats-slack`](specs/work-chats-slack/spec.md) tickets `01`–`07` **done** (Hub seams, live `SlackHttpChatProvider`, Settings paste + OAuth loopback PKCE).
7. **Nextcloud Talk / BBB:** Grill + Spike G + [ADR-0012](adr/0012-nextcloud-talk-chat-provider.md) + [`work-chats-nextcloud-talk`](specs/work-chats-nextcloud-talk/spec.md) tickets `01`–`07` **done** (in-tree `xbabel-talk`, live OCS, boot re-attach, Talk Stage partition; BBB Stage-only). **On `main`.**
8. **Babelfish:** Grill + Spike H + [ADR-0013](adr/0013-babelfish-draft-only-mcp.md) + spec [`babelfish-draft-mcp`](specs/babelfish-draft-mcp/spec.md) tickets `01`–`08` **done** (`xbabel-babelfish`, `--mcp`, Entwürfe, Accept prefill, Summary/Translate, OllamaHttpLlm). **On `main`.**
9. **Today:** Grill + prototype variant A + [ADR-0014](adr/0014-today-landing-section.md) + spec [`today`](specs/today/spec.md) **done** on `main`. Tickets `01`–`06` are done. The Today loop ([`today-loop`](specs/today-loop/spec.md), [ADR-0043](adr/0043-today-is-the-hub-loop.md), [ADR-0044](adr/0044-today-loop-layout-is-companion.md)) is also **done** on `main`: a fresh start opens **Today**; the first glance is the interrupt band, the day's agenda, and the rows that need a reply; opening a row keeps a compact **Today** companion beside the stream; the nine-icon rail is gone.
10. **Teams Session without a window:** [ADR-0015](adr/0015-teams-session-without-a-window.md) + spec [`teams-session-without-a-window`](specs/teams-session-without-a-window/spec.md) **done** on `main`. Tickets `01`–`04` are done. The interactive Hub starts one headless Chromium **Session** per Teams **Account**; the window is for sign-in, a **Call**, or a borrowed **MeetingStage**.
11. **Hub Settings:** [ADR-0016](adr/0016-passphrase-sealed-hub-backup.md) + spec [`hub-settings`](specs/hub-settings/spec.md) **done** on `main`. Tickets `01`–`09` are done. Four Settings areas, one **InterfaceLanguage**, and a passphrase-sealed **HubBackup**.
12. **Hub surface:** [ADR-0017](adr/0017-hub-surface-system.md) + spec [`hub-surface-system`](specs/hub-surface-system/spec.md) **done** on `main`. Tickets `01`–`07` are done. Shared shell only. Calendar grid, chat thread, and Settings forms stay a later pass.

## Daily upstream wave: engine part done (23.12.2026)

Take branch `feat/teams-engine-daily-sync-take` from `origin/main` `30a4643e4`. Every engine commit of the wave up to `340ca817` is taken, adapted, or skipped with a reason in [the ledger](../vendor/teams-engine/UPSTREAM_LEDGER.md). **Hub** and Jitsi mic APIs follow `4e31a9d6`. The upstream application shell stays out of tree. `origin/main` moved on with `public-readme`. Workspace version stays `0.1.0` (`v0.1.0` is already tagged). A new GitHub Arch package needs a version bump, tag, and push.

Not checked live: a **Call** on the regional hosts that `ec74d3f6` discovers, a **Session** on a partly blocked network (`d41ef1c7`), the background effect with a real camera (`3fa11900`, `340ca817`), and a **Personal** **Call**, whose cross-origin fetches no longer send cookies (`35c35abf`). A Jitsi microphone deserves a live check too: the engine can start with recording switched off (`microphone_pending`), and only the Teams call code switches it on. That code is older than this wave. See [live-call-test](./agents/live-call-test.md). The Windows parts of `d0f22633` and `f49f4473` are not built here.

Upstream has one newer commit, `0e56d07a` (Windows version resource of the upstream app); it touches nothing in this tree.

**Hub** ports: every one of the 68 commits and the lockfile commit `72974cdc` has a verdict and, where it applies, a ticket in [hub-upstream-ui-ports](./specs/hub-upstream-ui-ports/spec.md). 13 of them apply to the **Hub** and wait to be built.

Also still open:
- Building the **Hub** ports from their tickets
- Push of a merged `main` and a tagged GitHub release
- Public cutover stays owner-gated
- Browser, camera and microphone commits after the cursor (30.12.2026): 49 taken or adapted, 11 skipped, all in the ledger. The cursor stays, because other commits of that range (**Call**s, chat) are undecided. Not checked live: a **Call** with these changes, a PipeWire camera, the Windows and macOS parts
- New in the engine without a caller in the **Hub**: `CallCommand::SetSpeakerVolume`, the camera handed over from the **DeviceCheck** preview, the notice `calls.notice.speaking_while_muted`
- A PipeWire camera needs the `libpipewire-0.3` headers at build time; without them the engine builds without it. The package recipes install them and check the binary
- `UPSTREAM_CURSOR` stands at `0e56d07a`, the end of this wave (moved 29.12.2026). Later commits taken ahead of the cursor are in the ledger; the rest after it is open
- Follow-up **Hub** work named in the ledger: live-meeting banner, meeting-switch chrome, Graph team-list fallback, Presence In a call, last-active / OffWork, personal Favorites paint, card images, task dialogs, document shares, personal sign-in chrome, org-list drop of a removed guest, regional presence host, direct presence when its proxy answers 401, callers for `forget_dead_sign_in`, `forget_skype_tokens` and `StatusEvent::needs_sign_in`, a bot description and channel **Participants** in the @ picker, the 60 s limit on **Personal** downloads
