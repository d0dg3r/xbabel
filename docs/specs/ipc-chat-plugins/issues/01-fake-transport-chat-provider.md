# 01: Fake transport + IpcChatProvider

**What to build:** `xbabel-plugin` exposes `PluginTransport`, `FakePluginTransport`, and `IpcChatProvider` implementing `ChatProvider`. Hub can attach it for an **ExternalPlugin** **Account** and read `session_health`.

**Blocked by:** None (can start immediately)

**Status:** done

- [x] Crate `xbabel-plugin` with NDJSON/JSON-RPC request helper over `PluginTransport`.
- [x] `FakePluginTransport` scripts method → result/error for tests.
- [x] `IpcChatProvider` maps health/list/messages/send/mark-read onto RPC methods.
- [x] Hub `add_plugin_account` stores config (`#[serde(default)]`), attaches provider; no secrets on argv.
