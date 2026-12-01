# 05: StdioPluginTransport (NDJSON JSON-RPC)

**What to build:** Real child-process transport: write one JSON-RPC request line, read one response line on the plugin's stdin/stdout. Hub Settings attaches it from `PluginAccountConfig.command` + `args` instead of only the fake.

**Blocked by:** 01–04 done

**Status:** done

## Seams

1. **Codec** — `encode_request` / `decode_response` round-trip id/method/params/result/error without a process.
2. **Duplex transport** — `StdioPluginTransport` over injectable Read+Write (pipe/Cursor) implements `PluginTransport::call`.
3. **Process attach** — Hub `add_plugin_account(..., None)` spawns `command`+`args` with piped stdio and wraps `IpcChatProvider`; spawn failure → `StoreError` / no silent fake in non-test paths. Tests keep injecting fakes.

## Acceptance

- [x] Codec encodes a request line and decodes a matching result (and maps RPC error → `ProviderError`).
- [x] `StdioPluginTransport::call` round-trips over a duplex without spawning.
- [x] Hub without injected transport uses stdio spawn from config; secrets never on argv.
- [x] CI stays offline via injected `FakePluginTransport` in unit tests (plus optional python echo smoke for spawn).
