<div align="center">

<img src="assets/social-preview.png" alt="xbabel social preview: the lockup, the Today screen with a made-up day, and the pitch that calendars, meetings, calls, chat, and mail sit on one screen" width="720">

[![quality](https://github.com/d0dg3r/xbabel/actions/workflows/quality.yml/badge.svg)](https://github.com/d0dg3r/xbabel/actions/workflows/quality.yml)
![Rust 2024](https://img.shields.io/badge/Rust-2024-0B132B?style=flat-square)
![gpui-kit 0.7.1](https://img.shields.io/badge/gpui--kit-0.7.1-F5C542?style=flat-square&labelColor=0B132B)
![MIT](https://img.shields.io/badge/license-MIT-0B132B?style=flat-square)

</div>

xbabel is a native Linux desktop hub. Calendars, meetings, calls, chat, and mail sit on one screen, so you can see your day at a glance. It takes the useful slice of each original client. Everything else stays in that client, or becomes a feature request.

Teams runs through your own signed-in session and can break when Microsoft changes that app.

## See the day

A fresh start opens Today. It shows the next meeting with a join button, the day's agenda, the rows that need a reply, and what Babelfish proposes.

![Today in xbabel: the next meeting «Retro» with a Join now button, the day's agenda with four events, two rows that need a reply from Teams and Matrix, one Babelfish draft line and the Quick Links](docs/screenshots/today.png)

The week calendar puts every calendar source on one Monday-to-Sunday grid.

![Week view of the unified calendar: a month picker and three CalendarSources (Work, Personal, Waste collection) on the left, a Monday-to-Sunday time grid with colored UnifiedEvents, an all-day row and a line for the current time](docs/screenshots/calendar-week.png)

## Only what you need

An open chat is the useful slice: read, reply, quote, react. The rest of the original client stays there.

![An open Teams Org Direct Conversation with Anna Example: messages, a quoted reply, a Rust CodeBlock with a Copy button, a reaction, the Reply as bar above the composer, and the Context Inspector with Call, Meeting and Mail buttons](docs/screenshots/chat-open.png)

Drafts only ever propose. You accept or discard; nothing is sent on its own.

![The Drafts section with three Babelfish DraftProposals, one Create event and two Chat replies, and the selected Create event open with Accept and Discard buttons](docs/screenshots/drafts.png)

## Meet, call, contribute

A running call keeps microphone, camera, screen share, and hang up in one dock, with chat, mail, and calendar beside it.

![The Call Cockpit during a connected Teams Org Call with Anna Example: her monogram Avatar, the control dock with microphone, camera, screen share, hold and hang up, the in-call chat below, and docked Mails and Calendar panels with free slots on the right](docs/screenshots/call-cockpit.png)

Ctrl+K searches the local cache, also offline.

![The Command Palette open over Today with the query Anna: one UnifiedEvent, one Conversation and one Person as results](docs/screenshots/palette.png)

## People

People merged from your address books, with mail history beside a person.

![The People section listing eight made-up Persons with Avatars and example.com or example.org addresses, and a hint on the right to choose a Person](docs/screenshots/people.png)

All names, addresses and messages in the pictures are made up. The pictures come from [`scripts/dev/readme-screenshots.sh`](scripts/dev/readme-screenshots.sh), which runs the Hub headless on seeded test data; nobody edits them by hand.

Secrets stay in the OS keyring. Teams Session data never lands in plain files.

## Where xbabel stands

The full list, with a link to every spec, is [docs/FEATURES.md](docs/FEATURES.md).

### Works

- **Today** — a fresh start opens here: the day's agenda, the next meeting with a join button, rows that need a reply, **DraftProposal**s, Quick Links and RSS/Atom **NewsFeed**s. A row that needs a reply is every unread Direct **Conversation**, and a Group, **MeetingChat**, or **Channel** only when its **Provider** reports a mention or a reply to you. Opening a row keeps a compact **Today** companion beside the stream. Browse lists stay one step away from the title bar and `Ctrl+K`.
- **Calendar** — Outlook (Microsoft Graph), Google Calendar, CalDAV (Nextcloud, Radicale, iCloud) and read-only ICS, merged into **UnifiedEvent**s. Day, week, month and agenda views: a scrollable 24-hour time grid for day and week with an all-day row, and a month grid of equal week rows with multi-day bars, week numbers and «+N more». Conflicts, RSVP, and creating and editing events on writable **CalendarSource**s.
- **Smart-Join and MeetingStage** — recognizes Google Meet, Zoom, Jitsi, Nextcloud Talk, BigBlueButton and Teams links. The meeting opens in an isolated Chromium window, the **MeetingStage**; reminders respect your **QuietHours**. Jitsi meetings join natively as a guest **Call** and fall back to the **MeetingStage** for a lobby, E2EE or a refusal.
- **Chats, Groups and Channels** — one list per kind across all chat **Provider**s, keyboard triage, an explicit «Reply as» bar and **CodeBlock**s. Matrix, Slack and Nextcloud Talk list **Conversation**s, mark them read and send plain text. On Slack you can also react to a message and edit or delete your own. Out-of-process chat plugins talk to the **Hub** over JSON-RPC.
- **Call Cockpit** — microphone, camera, screen share, hold and hang up in one dock, with in-call chat, calendar and mail beside the **Call**. **HubCallDevices** and a **DeviceCheck** live in **Settings**.
- **People and mail** — **Person**s merged from Google and CardDAV address books, a live **DirectoryPerson** search, and explicit writes back to an address book. A **Person**'s **MailMessage**s from Gmail, Outlook and IMAP open from that **Person** or beside a **Call**. That person-centric mail history is what ships today.
- **Command Palette** — `Ctrl+K` finds **UnifiedEvent**s, **Conversation**s, **Channel**s and **Person**s in the local SQLite cache, also offline.
- **Babelfish** — a local MCP server (`xbabel --mcp`) for your own AI assistant, and translation and summaries through a local Ollama that you switch on in **Settings**. It may read and propose a **DraftProposal**; it never sends or calls on its own.
- **Transcript** — after a native **Call** the **Hub** can write a **Transcript** with whisper.cpp on your computer, without a cloud service and without an audio file. A **Transcript** of the whole **Call** needs the **TranscriptConsent** of every **Participant**.
- **Desktop** — a Linux tray with a **Presence** menu, global shortcuts through the XDG desktop portal, **Settings** for **Account**s, sources, **QuietHours** per **Context**, **InterfaceLanguage** (English or Deutsch CH) and **HubTextSize**, a passphrase-sealed **HubBackup**, and a local **DiagnosticEvent** log.

### Experimental: the Teams engine

Teams Org and Teams Personal run side by side, each in its own **Session** without a window. The **Hub** talks to Teams the way the Teams web client does, through your own signed-in **Session**. Expect it to break when Teams changes.

- Chat on both: click a message to reply with a quote, react, or edit and delete your own (with undo), and load older messages; images, link previews and incoming **ScheduledMessage**s show in the stream. Sending mentions, GIFs and **ScheduledMessage**s from the **Hub** is still open.
- Teams Org 1:1 and meeting **Call**s with camera, microphone, noise suppression and screen share on Wayland; your **Presence** choice is published to Teams Org.
- Teams Personal 1:1 **Call**s, incoming and outgoing, with ringing in the **Hub**.
- Still open: the chat list does not yet match the Teams web client in every case, **CallTone**s for Teams Personal, and Teams Personal group **Call**s.

### Preview

- **SIP softphone** — the dialer, **SpeedDial** and **Call** history work, but SIP itself is a stand-in: no network and no audio yet. The **Hub** says so on the Call card.

### Planned

- Smooth drawing during a native **Call**.
- More depth for Matrix and Nextcloud Talk (reactions, edits), replies and files for them and Slack, and their **Avatar**s.
- **Presence** publishing for more **Provider**s, and **Presence** control in the window when no tray runs.
- A real SIP stack, then SIP over TLS with TURN, hold and transfer.
- Screen share with system sound, background blur, and reconnecting long Teams **Call**s.
- Microsoft address books.
- Meeting notes saved to Obsidian, Nextcloud Notes or a Markdown folder, linked to the **UnifiedEvent**.
- A light color scheme, draggable panel splitters and device hotplug.
- macOS.
- A rudimentary mail client: one list of mail, read, reply, compose, archive, delete, mark read, and search. Folders, labels, mail rules, and signatures stay in the original mail client.

Further chat Providers can land after the daily-driver and feasibility tests. The rest stays in the original client, or becomes a feature request.

## Disclaimer

xbabel is an unofficial project. It is not affiliated with, endorsed by or supported by Microsoft, Google or Slack. Access to Teams, Google and Slack uses your own **Session**s and sign-ins, the same way their web clients do. That access may stop working whenever a service changes, and it may conflict with the policies of your organization. Check those policies before you connect a work **Account**.

## Install

Linux today, macOS follows. xbabel is developed on Arch Linux. Releases have an Arch package; for other distributions there are nightly builds.

### Arch Linux package

Each release on GitHub has an Arch package and a `SHA256SUMS` file. Download both, check the sum, then install:

```bash
gh release download v0.2.0 --repo d0dg3r/xbabel --pattern '*.pkg.tar.zst' --pattern SHA256SUMS
sha256sum -c SHA256SUMS
sudo pacman -U xbabel-0.2.0-1-x86_64.pkg.tar.zst
```

Replace `0.2.0` with the release you want. Downloading the two files from the Releases page in a browser works the same way. Start the **Hub** with `xbabel` or from your application menu.

For the **MeetingStage** and the Teams **Session**s, a Chromium-based browser must be installed: Chromium, Google Chrome, Brave, Microsoft Edge or Vivaldi (looked for in that order under `/usr/bin`).

### Nightly builds

Every night GitHub builds `main` for x86_64 if something changed. The files are on the [nightly pre-release](https://github.com/d0dg3r/xbabel/releases/tag/nightly), with a `SHA256SUMS` file. A nightly build may be broken.

| System | Install |
| --- | --- |
| Arch Linux | `sudo pacman -U ./xbabel-*.pkg.tar.zst` |
| Ubuntu 24.04 or newer, Debian 13 | `sudo apt install ./xbabel_*.deb` |
| Fedora 43 or newer | `sudo dnf install ./xbabel-*.rpm` |
| openSUSE Tumbleweed | `sudo zypper install --allow-unsigned-rpm ./xbabel-*.rpm` |
| Any distribution with Flatpak | `flatpak install --user ./xbabel-*.flatpak` |

The Flatpak starts the Chromium-based browser of your computer outside its sandbox, so the sandbox does not protect you from xbabel itself. The browser must be a normal package, not a Flatpak. Start at login does not work from the Flatpak yet.

### Build from source

You need a Rust toolchain for edition 2024 (Rust 1.85 or newer) and the system libraries the [PKGBUILD](packaging/arch/PKGBUILD) lists. On Arch Linux:

```bash
sudo pacman -S --needed rust clang cmake pkgconf git \
  libxkbcommon libxkbcommon-x11 wayland vulkan-icd-loader \
  libx11 libxcb libxext libxfixes libxdamage libxrandr libxcomposite \
  libdrm mesa libva fontconfig freetype2 openssl alsa-lib libpulse dbus glib2 zstd libpipewire

cargo run --release -p xbabel-app
```

The first build downloads a prebuilt libwebrtc and needs several GB of disk space. To build and install the Arch package from your checkout instead:

```bash
cd packaging/arch && makepkg -si
```

Runtime files stay outside the repository:

| | |
| --- | --- |
| Config | `~/.config/xbabel/config.toml` |
| Cache | `~/.local/share/xbabel/hub.sqlite` |
| Chromium data of the **Session**s | `~/.local/share/xbabel/profiles/` |

## Contribute

Issues and feature requests are welcome without a precondition. Small pull requests (docs, copy, obvious fixes) may land without a prior spec. Larger features start as an issue.

Please follow the [code of conduct](CODE_OF_CONDUCT.md). Crates, development commands, and the spec workflow are in [CONTRIBUTING.md](CONTRIBUTING.md).

## Documentation

Words in **bold** are defined in the [glossary](GLOSSARY.md). The design documents are partly in German: the [architecture decisions](docs/adr/), the [specs](docs/specs/README.md) and [FEATURES](docs/FEATURES.md) are mostly German; the glossary and this README are English.

- [CONTRIBUTING.md](CONTRIBUTING.md) — crates, development commands, issues and pull requests
- [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) — house rules for anyone who joins
- [SECURITY.md](SECURITY.md) — how to report a vulnerability
- [LICENSE](LICENSE) — MIT
- Slack emoji names come from [iamcal/emoji-data](https://github.com/iamcal/emoji-data), [MIT](crates/xbabel-slack/src/emoji_names.LICENSE)
