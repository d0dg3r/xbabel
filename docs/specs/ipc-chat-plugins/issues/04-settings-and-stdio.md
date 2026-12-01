# 04: Settings UI + optional stdio transport

**What to build:** Settings can add a plugin **Account** (command path, optional args, **Context**). Optional `StdioPluginTransport` for real subprocesses; CI remains on fakes.

**Blocked by:** 01 — Fake transport + IpcChatProvider

**Status:** done

- [x] Onboarding preset stores `PluginAccountConfig` without secrets in `config.toml`.
- [x] Enable/disable plugin **Account**.
- [x] Stdio transport deferred to ticket `05`; CI and Settings in `04` used injectable / fake transport.
