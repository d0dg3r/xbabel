# Spike H — Babelfish draft-only MCP

Throwaway probe. Not part of the Cargo workspace. Question: can a stdio MCP server expose whitelist Hub reads + `create_draft` (never send/call) against fake Hub state, with Content-Length framing a client can speak?

## Verdict

**Yes (tool surface + offline mock + stdio framing).**

| MCP tool | Spike behaviour |
| --- | --- |
| `list_contexts` / `list_accounts` / `list_conversations` | Fake Hub JSON (no secrets) |
| `get_thread_messages` / `list_unified_events` / `get_selected_context` | Fake cache window |
| `create_draft` | In-memory `DraftProposal` (`ChatReply` / `CalendarCreate` / `CalendarUpdate`) |
| `send_*` / `place_call` | **Absent** from `tools/list`; dispatch rejects |

Transport: MCP-style **Content-Length** JSON-RPC on stdio. Spike uses a **hand-rolled** framer; product crate may adopt official **`rmcp`** — framing and draft-only policy are what this spike locked.

Optional `OLLAMA_URL` smoke proves local LLM reachability; CI/product tests stay on `FakeBabelfishLlm`.

## How to re-run

```bash
cd spikes/babelfish-mcp
cargo run
```

Stdio server (for a client / manual pipe):

```bash
BABELFISH_MCP=1 cargo run --quiet
```

Example Cursor MCP snippet (paths adjust after product lands as `xbabel-app --mcp`):

```json
{
  "mcpServers": {
    "xbabel-babelfish": {
      "command": "cargo",
      "args": ["run", "--quiet"],
      "cwd": "/absolute/path/to/xbabel/spikes/babelfish-mcp",
      "env": { "BABELFISH_MCP": "1" }
    }
  }
}
```

Optional Ollama:

```bash
OLLAMA_URL=http://127.0.0.1:11434 OLLAMA_MODEL=llama3.2 cargo run
```

## Capture

Validated decision → ADR-0013 + Feature Spec `babelfish-draft-mcp`. Code here stays throwaway.
