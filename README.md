<div align="center">

<img src="assets/icons/xbabel.svg" alt="xbabel logo" width="112">

# xbabel

**A focused, native Rust communication & calendar hub — built with GPUI.**

</div>

---

## Vision & Scope

**xbabel** brings your work and personal communication together in one fast desktop app without becoming a bloated catch-all messenger:

- **Unified Calendar (Read/Write):** Outlook/Teams, Google Calendar, CalDAV (Nextcloud, Radicale, iCloud), and ICS feeds with iCal-UID/URL deduplication, RSVP, Smart-Join detection, and direct Teams/Jitsi/Meet link creation.
- **Microsoft Teams (Org & Personal):** Concurrent isolated sessions using the zero-admin-consent browser/WebView session pattern from [`rusty-teams`](https://github.com/danieldaeschle/rusty-teams).
- **Hybrid Calls & Meetings:** Native Rust WebRTC/RTP for Teams Org & SIP/VoIP; an isolated embedded Chromium `MeetingStage` inside xbabel for Google Meet, Zoom, Jitsi, Nextcloud Talk, and BigBlueButton.
- **Work Chats & Focus Contexts:** Parallel accounts grouped into **Work**, **Personal**, and **All** contexts with per-context quiet hours, local SQLite + FTS (`Ctrl+K`), system tray, global hotkeys, optional local MCP server (draft-only), and opt-in Babelfish translation/summaries.
- **Explicit Anti-Scope:** No email client, no consumer messengers (WhatsApp, Telegram, Signal, iMessage), and no social/gaming networks (Discord).

## Roadmap

1. **Milestone 1 — Daily-Driver MVP:** GPUI shell, multi-account contexts, SQLite/`Ctrl+K`, unified Read/Write calendar + Smart-Join, Teams (Org & Personal), and embedded `MeetingStage` (Jitsi & Google Meet).
2. **Milestone 2 — Telephony & Focus:** Native SIP/VoIP, system tray, global hotkeys, and scheduled quiet hours.
3. **Milestone 3 — Extended Work Chats & Plugin SDK:** Matrix, Slack, deeper Nextcloud Talk/BBB, and out-of-process JSON-RPC/IPC plugins.
4. **Milestone 4 — Intelligence & Babelfish:** Multi-provider local MCP server (read + `DraftProposal` only) and opt-in translation/summaries.

## Workspace Layout

- `crates/xbabel-core` — Domain types, provider capability contracts, and Smart-Join platform detection
- `crates/xbabel-store` — Local SQLite & full-text search cache boundaries
- `crates/xbabel-calendar` — Multi-source calendar aggregation and `UnifiedEvent` deduplication
- `crates/xbabel-teams` — Microsoft Teams (Org & Personal) provider module
- `crates/xbabel-stage` — Embedded Chromium `MeetingStage` controller boundaries
- `crates/xbabel-app` — Desktop GPUI application entrypoint

## Development

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

See [AGENTS.md](./AGENTS.md), [GLOSSARY.md](./GLOSSARY.md), [docs/adr/](./docs/adr/), and [spikes/README.md](./spikes/README.md) for the AI Hero Skills workflow and active prototype spikes.
