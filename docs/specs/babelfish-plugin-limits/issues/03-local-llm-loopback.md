# 03: The local LLM stays on this machine or uses https

**What to build:** The Ollama URL must pass `web_credentials::may_carry_credentials`: https anywhere, plain http only to loopback. See [spec](../spec.md).

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-babelfish/src/lib.rs`, `crates/xbabel-app/src/controller/settings.rs`

**Status:** done

- [x] `HubController::set_babelfish_ollama_base_url`: refuses `http://ollama.lan:11434`, accepts `http://127.0.0.1:11434` and `https://llm.example.org`.
- [x] `OllamaClient`: refuses a plain-http URL to another host before any request.
- [x] Catalog: English copy for the refusal.

## Comments

- 2026-12-14: RED: Settings stored `http://ollama.lan:11434`, and the client tried to connect. GREEN: both check `may_carry_credentials`. The old persist test now uses an https host.
