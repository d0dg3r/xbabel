# Feature Spec: IPC Chat Plugin Host

**Status:** done

## Problem Statement

Matrix and Teams chat are in-tree, but every new work-chat **Provider** (Slack, niche bridges, company bots) would otherwise force another compiled crate. ADR-0005 promised out-of-process plugins; without a host, community and personal Slack-style adapters cannot attach to the unified Chats rail.

## Solution

Ship a Hub-owned IPC host (`xbabel-plugin`) that talks newline-delimited JSON-RPC to a child process (or a fake in-process transport in tests) and implements `ChatProvider`. Settings can register an **ExternalPlugin** **Account** (command path, **Context**). Conversations merge into the same cached inbox as Teams/Matrix. Spike-free: fake transport is the primary seam; a sample echo plugin binary is optional polish.

## User Stories

1. As a user, I want to add an external chat plugin **Account** (command, **Context**), so that a third-party adapter appears beside Teams and Matrix.
2. As a user, I want plugin credentials never on the process argv or in `config.toml`, so that secrets stay in the OS keyring.
3. As a user, I want the plugin's **Conversation**s in the same Chats list with an account badge and **Context** filter, so that one inbox covers plugins.
4. As a user, I want list / latest page / send / mark-read through the plugin when its process is up, so that I can chat without a second app when the plugin supports it.
5. As a user, I want a plugin crash or RPC error to keep the cached list and show an error, so that Teams/Matrix stay usable.
6. As a user, I want automated tests to use a fake transport without spawning binaries, so that CI stays offline.
7. As a user, I want Call/Calendar plugin methods deferred, so that v1 stays a thin chat host.
8. As a user, I want Slack itself deferred to a later ticket (in-tree or plugin), so that the host lands first.

## Implementation Decisions

- **ADR-0010:** `xbabel-plugin` + NDJSON JSON-RPC on stdio; `IpcChatProvider: ChatProvider`.
- **Methods:** `session.health`, `chat.list_conversations`, `chat.latest_messages`, `chat.send_text`, `chat.mark_read`.
  A row of `chat.list_conversations` may carry `mentioned: true` when an unread message names the user; **Today** then lists it as a mention. Missing means `false`.
- **Transport trait:** `PluginTransport { call(method, params) -> Value }` with `FakePluginTransport` for tests and `StdioPluginTransport` for child stdio (ticket `05`).
- **Config:** `PluginAccountConfig` (id, account_id, context, name, enabled, command, args) with `#[serde(default)]`; `ProviderKind::ExternalPlugin`.
- **Hub:** `add_plugin_account` + `attach_chat_provider(IpcChatProvider)`; `None` transport → spawn stdio from command.

## Testing Decisions

1. **Fake transport seam (primary):** scripted RPC responses cover list/send/mark-read/errors into Hub inbox.
2. **Codec seam:** request/response framing round-trips without a child process.
3. **Duplex stdio seam:** `StdioPluginTransport` over injectable Read+Write (no binary required in CI).
4. No live Slack/Matrix plugin binary required in CI.

## Out of Scope

- Slack OAuth product; Call/Calendar/Presence plugin surfaces.
- WASM; auto-update of plugin binaries; signed plugin marketplace.
- Agent-autonomous send through plugins.

## Further Notes

- Glossary: **Account**, **ChatProvider**, **Provider**, **Conversation**, **Hub**, **Session**.
- Tickets: `01`–`04` done; `05` StdioPluginTransport + Hub spawn.
