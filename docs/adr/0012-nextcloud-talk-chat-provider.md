# Nextcloud Talk as In-Tree `ChatProvider` (Spreed OCS)

Work-chat Milestone continues with Nextcloud Talk beside Teams, Matrix, Slack, and IPC plugins in the unified Chats list. Talk is a first-class in-tree **Provider** behind `ChatProvider` (list, latest page, send plain text, mark-read). The stack is `reqwest` + hand-rolled Spreed OCS JSON (no Talk SDK). BigBlueButton stays **MeetingStage**-only (no chat product). Spike G (`spikes/nextcloud-talk`) validated room list filter (type 1+2), history, send, and mark-read with an offline mock.

## Considered Options

- **Stage-only polish without chat**: rejected for this wave; grill chose Talk inbox depth plus slim stage polish.
- **Stdio IPC plugin only**: rejected for v1 product Talk; Settings/Keyring quality matches Matrix/Slack better in-tree. Community bridges still use ADR-0010.
- **Native Talk WebRTC**: rejected; join/call URLs open the existing Chromium **MeetingStage** (ADR-0003).
- **In-tree `xbabel-talk` + Spreed OCS**: accepted.

## Consequences

- Auth v1: Nextcloud base URL + username in `config.toml` (`#[serde(default)]`); **app password** only in `SecretStore`. No OIDC loopback in v1.
- Conversation policy v1: Spreed `type` **1** (one-to-one) and **2** (group) only; drop public (`3`) and changelog (`4`).
- Calls from Talk: open Talk (and BBB from Smart-Join) in **MeetingStage** with a stable Chromium partition per Talk base URL; mute/leave/honest stage errors — no Stage UI redesign.
- Unified Chats rail: Talk **Conversation**s mix under the same **Context** filter and Quiet Hours as other providers.
- Out of v1: Federation UI, Circles, files, reactions, edits, native Talk VoIP, BBB chat.
- Feature specs under `docs/specs/work-chats-nextcloud-talk/`.
