# Provider Capability Contracts and Out-of-Process IPC Plugins

All integrations target uniform Rust capability contracts (`ChatProvider`, `CallProvider`, `CalendarProvider`, `PresenceProvider`), with core providers compiled in-workspace and third-party/external providers running out-of-process over a JSON-RPC/IPC protocol rather than WASM.

## Considered Options

- **WASM plugin sandbox**: rejected because real-world communication providers require native sockets, TLS, OAuth callbacks, and WebRTC/audio bindings that fight WASM sandboxing.
- **Hardcoded provider enums only**: rejected because an explicit contract boundary keeps internal crates decoupled and unlocks community plugins cleanly in Milestone 3.

## Consequences

Core crates (`xbabel-teams`, `xbabel-calendar`, etc.) depend only on `xbabel-core` contracts and never reach into each other's internals.
