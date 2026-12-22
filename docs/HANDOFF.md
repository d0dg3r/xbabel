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
12. **Hub surface:** [ADR-0017](adr/0017-hub-surface-system.md) + spec [`hub-surface-system`](specs/hub-surface-system/spec.md) **done** on `main`. Tickets `01`–`07` are done. Shared shell only. Calendar grid, chat thread, and Settings forms stay a later pass.

## Daily upstream wave paused (22.12.2026)

Take branch `feat/teams-engine-daily-sync-take` from `origin/main` `30a4643e4`. Engine takes and adapts landed through `6e67cdb0`. **Hub** and Jitsi mic APIs follow `4e31a9d6`. Live Org attach fakes answer `regionGtms` discovery without consuming the canned conversation page. Cursor stays at the previous value until remaining decided coverage allows. The upstream application shell stays out of tree. The primary checkout stays dirty and is not the merge target. `origin/main` moved on with `public-readme`; a local merge needs that tip. Workspace version stays `0.1.0` (`v0.1.0` is already tagged). A new GitHub Arch package needs a version bump, tag, and push.

Resume in inventory order after `6e67cdb0`:

Engine take or adapt:
- `6d6e0e60` adapt — chatsvc mentions of bots; **Hub** @ picker stays a port
- `ec74d3f6` adapt — calling/chatsvc authz regional hosts
- `e44855ff` adapt or skip after reading — idle hidden browser only if the **Hub** Session still holds one
- `19e5990e` adapt — chatsvc channel members and tags
- `3fa11900` take — temporal mask filter
- `d0f22633` take — Windows DirectShow virtual cameras (not built here)
- `8b00fdb7` adapt — chatsvc 1:1 send LocationLookupFailed
- `d41ef1c7` adapt — Session and chatsvc on a blocked network
- `015d88b7` take — Windows session test timing (not built here)
- `f49f4473` take — Windows camera motion (not built here)
- `340ca817` take — background effect leftover room pieces

Engine skip, still to ledger if missing:
- `11a3edc3`, `2b50c814`, `3e8efc07`
- earlier: `53bebb90`, `3e714261`, `96e0d8b6`, `112cde9d`, `5693026a`, `d3229686`

**Hub** ports (69), after a spec and tickets. Ports stay **Hub** GPUI work. Skip and already stay as judged in the briefing.

Browser: `a0f8ffd5`, `3b56f937`

Call UI: `508def5b`, `3c94707e`, `777ffb69`, `401890bd`, `71c5b2e6`, `b6e889a0`, `60e1dc9f`, `a1a1a2a4`, `69052631`

Chat UI: `de579985`, `9eea8306`, `a7fd3fbb`, `8f7d6a7b`, `3a639aad`, `10d669a3`, `178dca0c`, `bf9f97f2`, `fb23d402`, `e89d33b9`, `e631ee35`, `a16bb837`, `6d3da203`, `2d3cb4b3`, `23712bb3`, `63b46cbf`, `1fbdb64f`, `c375a5e6`, `c38b7398`, `7c22d7a6`, `d17ad4a3`, `c3b865bf`, `4fe603c1`, `439501fa`, `87892d78`, `5d3435d2`, `e3e11917`, `b96ee7b4`, `ed62562d`, `d9c371d2`, `7df21946`, `1f16c778`, `8bb82f43`, `4b62ce13`, `754d76d9`, `0834e3cc`, `8af86ce5`, `2a92ca37`, `a0bff188`, `3ffd87db`, `6eef0a17`, `1aa93a7d`, `4d5feb82`, `ad69bd0a`, `e8743247`, `2ad43337`, `14f2b0f0`, `32061fc6`, `b5b3f72a`, `07ec605a`, `52339457`, `7b58b9a5`, `d9e31026`, `5d275d39`, `85459767`, `afe2d510`, `64399c6b`

Lockfile: `72974cdc`

Also still open:
- Daily-sync scripts, ADR-0038, skill, timer, and `UPSTREAM_CURSOR` live uncommitted on the primary checkout, not on this take branch
- Spec and tickets for the **Hub** ports, then TDD
- Review and draft PR of this take wave
- Push of a merged `main` and a tagged GitHub release
- Public cutover stays owner-gated
- Do not advance `UPSTREAM_CURSOR` to tip until decided coverage allows
- Follow-up **Hub** work named in the ledger: live-meeting banner, meeting-switch chrome, Graph team-list fallback, Presence In a call, last-active / OffWork, personal Favorites paint, card images, task dialogs, document shares, personal sign-in chrome, org-list drop of a removed guest, regional presence host
