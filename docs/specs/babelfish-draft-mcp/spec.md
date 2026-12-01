# Feature Spec: Babelfish — Draft-Only MCP & Opt-In Local LLM

**Status:** ready-for-agent

## Problem Statement

The user wants agent help (Cursor / local tools) and in-app translate/summary without giving any agent the power to send chats, place calls, or mutate calendars silently. Today `DraftProposal` exists in the domain glossary but there is no MCP surface, no draft inbox, and no local LLM seam.

## Solution

Ship **Babelfish**: headless `xbabel-app --mcp` (stdio MCP) with a strict read whitelist plus `create_draft`, and an opt-in Hub UI (Settings toggle, rail «Entwürfe», translate/summary on the open thread or selected **UnifiedEvent**). All paths write the same SQLite-backed **DraftProposal** store. Accept prefills the chat Composer or Event-Editor; the human still sends or saves. LLM calls go to local Ollama by default. Spike H (`spikes/babelfish-mcp`) proved framing + draft-only tools.

## User Stories

1. As a user, I want Babelfish **off by default** so nothing talks to an LLM until I opt in.
2. As a user, I want to set Ollama base URL and model in Settings.
3. As a user, I want translate default language `de-CH` with an optional per-command override.
4. As a user, I want Cursor (or another MCP client) to spawn `xbabel-app --mcp` over stdio.
5. As a user, I want the MCP server to list my **Context**s without exposing secrets.
6. As a user, I want the MCP server to list **Account**s and **Conversation**s for a **Context** without tokens.
7. As a user, I want the MCP server to read a limited thread page and a calendar window of **UnifiedEvent**s.
8. As a user, I want the MCP server to know the selected **Context**.
9. As a user, I want the MCP server to create a **DraftProposal** (chat reply or calendar create/update) only.
10. As a user, I want no MCP tool that sends messages, places calls, reacts, or writes mail.
11. As a user, I want drafts persisted in SQLite across restarts.
12. As a user, I want each draft bound to a **Context** so the inbox filters correctly.
13. As a user, I want a Hub rail «Entwürfe» with a count badge.
14. As a user, I want to preview a draft and Accept (prefill Composer / Event-Editor) or discard.
15. As a user, I want Accept never to auto-send or silently create calendar events.
16. As a user, I want in-app Summary / Translate on the open thread (and optional selected **UnifiedEvent**) to create drafts in the same store.
17. As a user, I want a running desktop Hub and `--mcp` process to coexist (SQLite WAL).
18. As a user, I want tokens and keyring material never sent to the LLM or returned from MCP tools.
19. As a user, I want honest errors when Ollama is down — no fake success draft.
20. As a user, I want automated tests to use `FakeBabelfishLlm` and never hit live Ollama in CI.
21. As a developer, I want a single `DraftStore` API shared by MCP and UI.

## Implementation Decisions

- **ADR-0013:** Crate `xbabel-babelfish`; Hub wires Settings, rail, `--mcp`, and Accept prefill.
- **Domain:** Extend **DraftProposal** with `kind` (`ChatReply` | `CalendarCreate` | `CalendarUpdate`), `context_id`, and calendar fields as required; keep id / account / conversation / body.
- **DraftStore:** SQLite table in `hub.sqlite`; delete on discard; Accept removes or marks consumed after prefill.
- **MCP:** Stdio Content-Length JSON-RPC; tools exactly as Spike H; product may use `rmcp` with the same names/policy.
- **LLM:** `BabelfishLlm` + `FakeBabelfishLlm` + `OllamaHttpLlm`; prompts only whitelist payloads.
- **Config:** `#[serde(default)]` Babelfish block (enabled=false, ollama_base_url, model, translate_default=`de-CH`).
- **UI scope:** No background batch translation of the whole inbox.

## Testing Decisions

1. **DraftStore seam (primary):** create / list-by-context / discard / accept-prefill behaviour with SQLite test DB or store double.
2. **MCP tool policy:** `tools/list` never contains send/call; `create_draft` persists; forbidden names error.
3. **LLM port:** `FakeBabelfishLlm` drives UI summary/translate tests; no network in CI.
4. **Settings / default-off:** Hub hides Babelfish actions and does not start MCP helpers when disabled.
5. **Prior art:** Spike H mock + stdio pipe; existing `SecretStore` / config `#[serde(default)]` tests.

## Out of Scope

- Autonomous send, calls, reactions, mail **DraftProposal** product surface.
- Cloud LLM as default; multi-provider LLM router.
- Background batch translate/summary of all conversations.
- Redesign of Chats or Calendar rails beyond «Entwürfe» + prefill.
- Shipping the throwaway spike binary as the product MCP entrypoint.

## Further Notes

- Glossary: **DraftProposal**, **Context**, **Account**, **Conversation**, **UnifiedEvent**, **Hub**, **Session**.
- Spike H README documents Cursor `mcp.json` shape; product command becomes `xbabel-app --mcp`.
- Ticket order: domain/store → LLM fake → MCP headless → Settings → Entwürfe UI → translate/summary → Accept prefill → Ollama live polish.
