# xbabel — Cursor Handoff & Current State

> **Live seams:** use [`docs/specs/README.md`](specs/README.md) and the active feature’s `spec.md` / `issues/`. This file is milestone notes and a crate map; it may lag the current branch.

## Project Status

- **Repository:** `/home/joe/Development/example-org/xbabel`
- **Current integration branch (library Provider):** `feat/teams-library-provider` — ADR-0018 + spec [`teams-library-provider`](specs/teams-library-provider/spec.md) tickets `01`–`14` **done** (rusty-teams `session`/`chatsvc`/`calling` in-process; Hub Call/Channel/rich actions; page-bridge quarantined for library-owned surfaces).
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
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo run -p xbabel-app -- --check
cargo run -p xbabel-app
```

Optional local hook: `git config core.hooksPath .githooks` (runs guardrails only).

Parallel implement-spec worktrees: export `CARGO_TARGET_DIR` to repo `target-shared/`.

Local runtime state (outside git):
- Config: `~/.config/xbabel/config.toml`
- SQLite DB: `~/.local/share/xbabel/hub.sqlite`
- Browser profiles: `~/.local/share/xbabel/profiles/`

## Roadmap (high level)

1. Land / review `feat/teams-library-provider` onto the integration trunk (`feat/hub-surface-system` or `main` as agreed).
2. **Hub surface:** [ADR-0017](adr/0017-hub-surface-system.md) + [`hub-surface-system`](specs/hub-surface-system/spec.md) — shared shell polish; calendar grid / chat thread / Settings forms may stay later passes.
3. Earlier milestones (page-bridge chat, Person/mail, telephony, Matrix/Slack/Talk, Babelfish, Today, session-without-window, Hub Settings) are **done** on `main` — see [`docs/specs/README.md`](specs/README.md).
