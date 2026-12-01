# Out-of-Process IPC Host for `ChatProvider` Plugins

ADR-0005 requires third-party **Provider**s to run out-of-process over JSON-RPC/IPC, not WASM. After in-tree Teams and Matrix chat, the Hub gains a thin plugin host that speaks newline-delimited JSON-RPC on a child process stdio (or an in-process fake transport in tests) and exposes the same `ChatProvider` contract to the unified inbox.

## Considered Options

- **In-tree Slack next**: deferred; OAuth and product scope are larger than proving the plugin seam, and Slack can ship later as either in-tree or a plugin.
- **gRPC / HTTP localhost**: rejected for v1 — heavier deps and another port to manage; stdio keeps the plugin as a single subprocess.
- **JSON-RPC over stdio (NDJSON)**: accepted — maps 1:1 onto `ChatProvider` methods; `RecordingProcessSpawner` / fake transport keep CI offline.

## Consequences

- New crate `xbabel-plugin` owns transport, codec, and `IpcChatProvider`.
- v1 covers **chat only** (`session_health`, list, latest page, send, mark-read). `CallProvider` / calendar plugins are later ADRs.
- Plugin **Account**s use `ProviderKind::ExternalPlugin(id)`; executable path + args live in config; secrets stay in `SecretStore` when the Hub injects them (never on the plugin argv).
- A failing plugin leaves the cached inbox intact (same error rules as Teams/Matrix).
- **Stdio:** `StdioPluginTransport` / `spawn_stdio_transport` speak NDJSON JSON-RPC on child stdin/stdout. Hub `add_plugin_account(..., None)` spawns from config; unit tests inject `FakePluginTransport` or duplex pipes so CI stays offline-friendly (one optional python echo smoke for spawn).
- Specs under `docs/specs/ipc-chat-plugins/`.
