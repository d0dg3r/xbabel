# Matrix as In-Tree `ChatProvider` (`matrix-sdk`)

Work-chat Milestone («More work chats») adds Matrix beside Teams in the unified Chats list. Matrix is a first-class in-workspace **Provider** behind the existing `ChatProvider` contract (list, latest page, send plain text, mark-read). The stack is `matrix-sdk` `0.20.x` with `e2e-encryption`. Spike E (`spikes/matrix-chat`) validated restore_session / sync / joined_rooms / send mapping. Slack follows as ADR-0011; IPC plugins as ADR-0010.

## Considered Options

- **Raw Client-Server HTTP without SDK**: rejected; sync, crypto, and room state reinvent what `matrix-sdk` already owns.
- **Out-of-process IPC plugin from day one**: rejected for the first Matrix slice; in-tree lands a usable inbox sooner; IPC host remains the community path (ADR-0005).
- **`matrix-sdk` in `xbabel-matrix`**: accepted — maps cleanly onto `ChatProvider`; multiple Matrix **Account**s stay First-Class (ADR-0004).

## Consequences

- Auth v1: homeserver URL + MXID + device id in `config.toml` (`#[serde(default)]`); **access token** (and optional refresh) only in `SecretStore` / OS keyring — never plain disk. Spike finding: `restore_session` requires user_id + device_id, not token alone.
- Room policy v1: **DMs** (`is_direct`) plus non-public joined group rooms; skip publicish lobbies; no Spaces UI.
- E2EE: SDK crypto enabled; decrypt best-effort. Undecryptable rooms stay listed with a Hub fallback («in Element öffnen») rather than dropping them.
- Unified Chats rail: Matrix **Conversation**s mix with Teams under the same **Context** filter and account badges; Quiet Hours reuse existing per-**Context** windows for sound/desktop notify.
- No Matrix VoIP / Element Call in this feature — video stays **MeetingStage** / SIP / Teams Org **Call**.
- Feature specs live under `docs/specs/work-chats-matrix/` after this ADR.
