# Slack as In-Tree `ChatProvider` (Web API)

Work-chat Milestone continues with Slack beside Teams, Matrix, and IPC plugins in the unified Chats list. Slack is a first-class in-tree **Provider** behind `ChatProvider` (list, latest page, send plain text, mark-read). The intended stack is `reqwest` + hand-rolled Slack Web API JSON (no heavy SDK); Hub seams ship with a fake first, live Web API as polish. Spike F (`spikes/slack-chat`) validated OAuth v2 URL shape, `auth.test`, `conversations.list` (im/mpim/private), history, and `chat.postMessage`, including an offline mock filter.

## Considered Options

- **Stdio IPC plugin only**: rejected for v1 product Slack; OAuth/Keyring and Settings quality match Matrix better in-tree. Community bridges still use ADR-0010.
- **Socket Mode / Events API push**: deferred; Hub refresh polling is enough for v1 inbox freshness.
- **Bot-token-only**: rejected as primary; grill chose **user** OAuth so the Hub acts as the signed-in person.
- **In-tree `xbabel-slack` + Web API**: accepted.

## Consequences

- Auth v1: Loopback OAuth v2 (`user_scope`) with PKCE; `client_id` may live in binary/config; **client_secret**, user token, and refresh (if any) only in `SecretStore`. Token-paste Settings fallback for Dev/Break-glass. Spike finding: `oauth.v2.access` still expects `client_secret` even with `code_verifier`.
- Config non-secrets (`#[serde(default)]`): `team_id`, `team_name`, `user_id`, enabled, **Context**, account link.
- Conversation policy v1: **IMs + MPIMs + private channels** the user already belongs to (map private → `ConversationKind::Group`); no public channels; no directory/join UI.
- No Slack Threads / files / reactions / Huddles / Calls in this feature.
- Unified Chats rail: Slack **Conversation**s mix with Teams/Matrix under the same **Context** filter and account badges; Quiet Hours reuse existing per-**Context** windows.
- Feature specs under `docs/specs/work-chats-slack/`.
