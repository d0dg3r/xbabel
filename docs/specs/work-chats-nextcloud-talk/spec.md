# Feature Spec: Work Chats — Nextcloud Talk (`ChatProvider` + Stage polish)

**Status:** ready-for-agent

## Problem Statement

Teams, Matrix, and Slack already fill the Hub Chats rail, but Nextcloud Talk still lives in the browser or Talk app. The user cannot see Talk 1:1 and group rooms under the same **Context** filter, Quiet Hours, or account badges, and joining Talk/BBB meetings still needs only the thin Smart-Join path without a Talk-account partition. BBB has no Hub chat product — only meetings.

## Solution

Add Nextcloud Talk as an in-tree **Provider** (`xbabel-talk`, ADR-0012) behind `ChatProvider`. Settings add one or more Talk **Account**s (base URL, username, app-password in the OS keyring). Synced **Conversation**s (1:1 + closed groups) merge into the unified Chats list. Open a thread for the latest page, mark-read, and send plain text. Starting/joining a Talk call (and existing BBB Smart-Join) uses the Chromium **MeetingStage** with a stable partition per Talk base URL, plus mute/leave and honest stage errors. Spike G (`spikes/nextcloud-talk`) proved the OCS mapping with dry-run and mock.

## User Stories

1. As a user, I want to add a Talk **Account** (base URL, username, app-password, **Context**) in Settings.
2. As a user, I want several Talk **Account**s at once (Work and Personal Nextclouds).
3. As a user, I want the app-password only in the OS keyring, never in `config.toml`.
4. As a user, I want base URL and username in config (non-secret) so the Hub can restore after restart.
5. As a user, I want Talk **Conversation**s mixed with Teams/Matrix/Slack, with an account badge.
6. As a user, I want the **Context** filter to hide Talk chats outside the selected **Context**.
7. As a user, I want title, unread, and latest line from the local cache when the Hub opens.
8. As a user, I want only 1:1 and closed group rooms — no public lobbies or changelogs.
9. As a user, I want opening a Talk **Conversation** to show the latest page when the **Session** is up.
10. As a user, I want the cached list to stay visible when Talk is down.
11. As a user, I want to send plain text in an open Talk **Conversation**.
12. As a user, I want a failed send to leave the cached list and show the error.
13. As a user, I want opening a **Conversation** to mark it read when the **Session** is up.
14. As a user, I want Quiet Hours to gate sound/desktop notify per **Context** while unread badges still update.
15. As a user, I want enabling/disabling a Talk **Account** like other sources.
16. As a user, I want sync/send errors without wiping other Hub state.
17. As a user, I want joining a Talk call (or BBB from Smart-Join) to open **MeetingStage** with mute/leave.
18. As a user, I want a stable Chromium partition per Talk base URL so cookies/session survive restarts without tokens on plain disk.
19. As a user, I want an honest error when the Stage process dies — not a blank window.
20. As a user, I want no BBB chat inbox and no native Talk WebRTC in this feature.
21. As a user, I want automated tests to use a fake provider / mock HTTP without a live Nextcloud.

## Implementation Decisions

- **ADR-0012:** New crate `xbabel-talk`; Hub attaches as another `ChatProvider`. Live OCS via `reqwest` after Hub seams.
- **Auth:** App-password paste; Basic Auth + `OCS-APIRequest: true`; secrets via `SecretStore` only.
- **List:** Spreed `type` 1 → Direct, 2 → Group; drop 3/4.
- **Stage polish:** Partition naming from Talk base URL; mute/leave reuse; fail closed with Hub error copy.
- **Config:** `#[serde(default)]` fields.
- **BBB:** MeetingStage/Smart-Join only — no `ChatProvider`.

## Testing Decisions

1. **Hub `ChatProvider` seam (primary):** Fake Talk provider covers list merge, **Context**, history/send/mark-read, errors.
2. **Settings / secrets:** App-password only in `SecretStore`; config holds base URL + username.
3. **OCS mock HTTP:** Injectable base URL; CI uses fakes. Spike G remains the compile/live probe.
4. **Stage polish:** Unit/controller tests for partition key + error surfacing; no live Chromium in CI.

## Out of Scope

- BBB chat; Federation UI; Circles; files; reactions; edits; native Talk VoIP.
- OIDC/loopback login for Nextcloud; Stage UI redesign; screen-share special-casing.
- Agent-autonomous send; command-palette search over **Conversation**s.

## Further Notes

- Glossary: **Account**, **ChatProvider**, **Provider**, **Conversation**, **Hub**, **Session**, **Context**, **MeetingStage**.
- Prior art: Matrix/Slack Hub seams, ADR-0003 MeetingStage, Spike G.
- Tickets: `01` account+fake → `02` inbox → `03` thread/mark-read → `04` send → `05` Settings → `06` live OCS → `07` Stage polish.
