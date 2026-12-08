<div align="center">

<img src="assets/icons/xbabel-lockup.svg" alt="xBabel — MEET · CHAT · CAL" width="340">

**One native desktop hub for calendars, meetings, and work chat.**

Rust · GPUI · Linux first

![Rust 2024](https://img.shields.io/badge/Rust-2024-0B132B?style=flat-square)
![gpui-kit 0.7.1](https://img.shields.io/badge/gpui--kit-0.7.1-F5C542?style=flat-square&labelColor=0B132B)
![MIT](https://img.shields.io/badge/license-MIT-0B132B?style=flat-square)

</div>

xbabel keeps work and personal accounts in one fast app: schedules, join links, Teams, and the meetings you actually open. It stays a hub. It does not become a catch-all messenger.

Accounts run side by side and sit in **Work**, **Personal**, or **All**. Quiet hours follow the context. Secrets stay in the OS keyring. Teams cookies and tokens never land in plain files.

## In the app

| | |
| --- | --- |
| **Calendar** | Outlook/Teams, Google Calendar, CalDAV (Nextcloud, Radicale, iCloud), and ICS. Day, week, month, and agenda, with overlap columns, conflicts, RSVP, and an editor for create, edit, and repeat. |
| **Smart-Join** | One `UnifiedEvent` when the same meeting shows up on more than one source. The join link picks the platform. |
| **MeetingStage** | An isolated Chromium window inside the hub for Jitsi and Google Meet, with a live timer, mute, and leave. A reminder fires five minutes before. |
| **Teams** | Org (`teams.cloud.microsoft`) and Personal (`teams.live.com`) at the same time, each in its own browser profile. Chat and 1:1 calls use that live session. |
| **Find** | `Ctrl+K` over a local SQLite cache with full-text search. The palette works offline. |

Person-centric mail history — a person's messages, not an inbox — is specified and not in the shell yet. See [ADR-0007](docs/adr/0007-person-centric-mail-history.md).

**Out of scope:** a mail client, WhatsApp, Telegram, Signal, iMessage, and Discord.

## Roadmap

| | | |
| --- | --- | --- |
| **1** | Daily driver | Hub shell, contexts, calendar read/write, Smart-Join, Teams sessions, MeetingStage. **In the tree.** |
| **1b** | Teams page bridge | Live chat list, thread send/read, and Org call controls via the Teams page. Spec: [teams-page-bridge](docs/specs/teams-page-bridge/spec.md). |
| **2** | Person & mail | Address books sync into a **Person**; mail history opens from chat/call/meeting participants — not an inbox. Spec: [person-mail](docs/specs/person-mail/spec.md) (tickets `01`–`07` done). |
| **3** | Telephony & focus | Native SIP/VoIP, tray, global hotkeys, Quiet Hours. Spec: [telephony-focus](docs/specs/telephony-focus/spec.md). |
| **4** | More work chats | Matrix, IPC plugins, Slack, Nextcloud Talk **in the tree**. |
| **5** | Babelfish | Local MCP that may only draft. Translation and summaries stay opt-in. Spike H + [ADR-0013](docs/adr/0013-babelfish-draft-only-mcp.md) + [spec](docs/specs/babelfish-draft-mcp/spec.md) tickets `01`–`08` **done**. |
| **6** | Settings a daily driver misses | **Account** label, **Context**, replace a secret, disconnect after a question. Then sources, appearance, call devices, notifications, startup, sync interval and time zone. First spec: [settings-account-lifecycle](docs/specs/settings-account-lifecycle/spec.md). |
| **7** | Live telephony | Linux tray, global shortcuts, and audible SIP on the seams that already exist. Spec: [telephony-live](docs/specs/telephony-live/spec.md). |
| **8** | Meeting notes | Take notes during a **Call** or **MeetingStage** and save them to Obsidian, Nextcloud Notes, or another notes tool, linked to the **UnifiedEvent** and its **Participant**s. Planned; no spec yet. See [FEATURES](docs/FEATURES.md). |

## Crates

| Crate | Owns |
| --- | --- |
| [`xbabel-core`](crates/xbabel-core) | Domain types, provider traits, Smart-Join, `PersonMailIndex`, secret and browser boundaries |
| [`xbabel-store`](crates/xbabel-store) | `config.toml`, OS keyring, SQLite and FTS |
| [`xbabel-calendar`](crates/xbabel-calendar) | CalDAV, ICS, Google, Outlook, merge |
| [`xbabel-mail`](crates/xbabel-mail) | Graph/Google/IMAP person & mail sync |
| [`xbabel-sip`](crates/xbabel-sip) | SIP softphone seam (ADR-0008) |
| [`xbabel-matrix`](crates/xbabel-matrix) | Matrix chat seam (ADR-0009) |
| [`xbabel-plugin`](crates/xbabel-plugin) | IPC chat plugin host (ADR-0010; fake + stdio NDJSON) |
| [`xbabel-teams`](crates/xbabel-teams) | Dual Teams sessions, Graph calendar, chat and call bridge |
| [`xbabel-stage`](crates/xbabel-stage) | Chromium MeetingStage, CDP, reminders |
| [`xbabel-babelfish`](crates/xbabel-babelfish) | *(planned)* Draft-only MCP + local LLM (ADR-0013) |
| [`xbabel-app`](crates/xbabel-app) | GPUI shell (`--mcp` planned) |

## Develop

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo run -p xbabel-app -- --check
cargo run -p xbabel-app
```

Runtime files stay outside git:

| | |
| --- | --- |
| Config | `~/.config/xbabel/config.toml` |
| Cache | `~/.local/share/xbabel/hub.sqlite` |
| Browser profiles | `~/.local/share/xbabel/profiles/` |

## Read next

[Glossary](GLOSSARY.md) · [Decisions](docs/adr/) · [Specs](docs/specs/README.md) · [Handoff](docs/HANDOFF.md) · [Agents](AGENTS.md)
