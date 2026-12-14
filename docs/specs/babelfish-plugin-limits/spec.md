# Feature Spec: Babelfish and Plugin Limits

**Status:** done

Wave 3 of the [audit 2026-12-13](../../audit/2026-12-13-fehler-luecken-plan.md), findings B7, B8, B11 and B14.

## Problem Statement

Three local surfaces trust their peer too much:

- **MCP** (`xbabel --mcp`): `create_draft` stores any `account_id`, `context_id` and `conversation_id`. Accepting a **DraftProposal** ignores a failed open, and the text lands in the composer of whichever **Conversation** is open, so a prompt injection can steer text to the wrong person. The send ban is `name.contains("send")`, and a message may announce any `Content-Length`.
- **Local LLM**: `ollama_base_url` may be any host over plain http, and whole **Conversation**s go there.
- **IPC plugins**: a plugin inherits the **Hub**'s environment, including `DBUS_SESSION_BUS_ADDRESS`, and with it every keyring entry. A reply line has no length limit. The child is never killed. The plugin picks the **Context** of each **Conversation** itself.

## Solution

Each surface checks what it gets:

- `create_draft` accepts only a configured **Account** in its own **Context**, and a known **Conversation** of that **Account**. Accepting a chat **DraftProposal** prefills only when its **Conversation** opened.
- The MCP server dispatches only listed tools and refuses frames over 8 MiB.
- The local LLM gets plain http only on this machine; another host needs https.
- Plugins start with a cleared, minimal environment. Their reply lines are capped at 1 MiB, they are killed when dropped, and their **Conversation**s take the **Context** from the plugin **Account**'s config.

## Tickets

- [01: MCP checks drafts, tools and frames](issues/01-mcp-checks.md) (`done`)
- [02: Accepting a chat draft prefills only its own Conversation](issues/02-accept-only-its-conversation.md) (`done`)
- [03: The local LLM stays on this machine or uses https](issues/03-local-llm-loopback.md) (`done`)
- [04: Plugins run with a minimal environment and limits](issues/04-plugin-limits.md) (`done`)

## User Stories

1. As a **Hub** user, I want an assistant over MCP never to put text into a **Conversation** it did not name, or into one of another **Account**.
2. As a **Hub** user, I want my **Conversation**s to reach the local LLM only on this machine or over https.
3. As a **Hub** user, I want a plugin not to read my keyring or hang the **Hub**.

## Implementation Decisions

- **Draft checks** (`xbabel-babelfish` `McpServer::create_draft`):
  - `account_id` must be in `HubConfig.accounts`, and `context_id` must equal that **Account**'s **Context**.
  - A `ChatReply` needs a `conversation_id`. That **Conversation** must be in the store with the same `account_id`.
  - A `CalendarUpdate` needs an `event_id` known to the store.
  - Errors are JSON-RPC tool errors with a fixed text.
- **Tool dispatch** (`call_tool`): a name not in `tool_names()` is refused before any match, with a test that `tools/list` equals `tool_names()`. The send/call ban stays as a second line.
- **Framing** (`read_message`): a `Content-Length` over 8 MiB, or a header line over 8 KiB, ends the request with an error before allocating.
- **Accept** (`HubController::accept_draft`): a `ChatReply` prefills the composer only after `open_conversation` succeeds. Otherwise it returns an error and keeps the **DraftProposal**.
- **LLM URL** (`xbabel-babelfish` `OllamaClient`, `set_babelfish_ollama_base_url`): the URL must pass `web_credentials::may_carry_credentials` (https anywhere, http only to loopback). Settings refuses other URLs with catalog copy. The client refuses them too, for configs written by hand.
- **Plugins** (`xbabel-plugin` `spawn_stdio_transport`):
  - `env_clear()`, then only `PATH`, `HOME`, `LANG`, `LC_ALL` and `XDG_RUNTIME_DIR` from the **Hub**.
  - A reply line over 1 MiB is an error.
  - `ChildStdioTransport` kills and reaps its child in `Drop`.
  - `IpcChatProvider` takes the plugin **Account**'s **Context** and ignores the `context` field on the wire.

## Testing Decisions

- MCP: unit tests on `McpServer` with a temp `SqliteHubStore` for each refusal, and one accepted draft. Framing tests on an in-memory reader.
- Accept: a controller test where the named **Conversation** cannot open leaves the composer empty and the **DraftProposal** in place.
- LLM URL: Settings refuses `http://ollama.lan`, accepts `http://127.0.0.1:11434` and `https://llm.example.org`; the client refuses before any request.
- Plugins: a shell-script plugin prints its environment (no `DBUS_SESSION_BUS_ADDRESS`), a long line fails, and dropping the transport ends the child.

## Out of Scope

- A sandbox for plugins (namespaces, seccomp). The minimal environment closes the keyring path the audit names.
- The other wave 3 findings.
