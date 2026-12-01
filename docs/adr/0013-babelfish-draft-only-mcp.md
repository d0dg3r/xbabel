# Babelfish Draft-Only MCP + Opt-In Local LLM

xbabel gains **Babelfish**: a draft-only local MCP surface and opt-in Hub UI (translate / summarise) that may only create **DraftProposal**s. Humans accept via the «Entwürfe» rail (Composer / Event-Editor prefill) — never auto-send, never place calls. Spike H (`spikes/babelfish-mcp`) validated Content-Length stdio framing, whitelist read tools, and `create_draft` against fake Hub state with **no** send tools.

## Considered Options

- **Cloud LLM as default**: rejected; grill locked local Ollama first (configurable base URL), cloud only as a later explicit opt-in.
- **MCP tools that send / call**: rejected; AGENTS.md draft-only rule and product trust model require human Accept.
- **Separate daemon + custom IPC**: rejected for v1; `xbabel-app --mcp` reuses Hub crates over stdio (SQLite WAL beside a running desktop Hub).
- **Accept = immediate `send_text` / calendar write**: rejected; Accept prefills Composer or Event-Editor so the human still presses Send / Save.
- **In-tree `xbabel-babelfish` + headless `--mcp`**: accepted.

## Consequences

- New crate `xbabel-babelfish`: MCP tool handlers, `DraftStore` (SQLite `draft_proposals`), `BabelfishLlm` trait with `FakeBabelfishLlm` + `OllamaHttpLlm`.
- `DraftProposal` gains `kind` (`ChatReply` | `CalendarCreate` | `CalendarUpdate`), `context_id`, and calendar fields as needed; reactions / mail-send stay out of v1.
- MCP read whitelist only: `list_contexts`, `list_accounts`, `list_conversations`, `get_thread_messages`, `list_unified_events`, `get_selected_context` — never tokens, keyring payloads, or raw secret material in prompts or tool results.
- Settings: Babelfish toggle **default off**, Ollama base URL + model, translate default `de-CH` (+ command override). UI Summary/Translate and MCP `create_draft` share one `DraftStore` / Accept pipeline.
- Hub rail «Entwürfe» (badge = count); filter by active **Context**.
- Spike stack was hand-rolled framing; product may adopt official `rmcp` — policy and tool names stay as grilled.
- Feature specs under `docs/specs/babelfish-draft-mcp/`.
- Out of v1: autonomous send/calls, mail drafts as product surface, reactions, background batch translate, Cloud-LLM default.
