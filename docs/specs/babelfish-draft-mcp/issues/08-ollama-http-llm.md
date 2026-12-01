# 08: OllamaHttpLlm Live-Polish

**What to build:** `OllamaHttpLlm` talks to the configured local Ollama base URL/model; failures surface honestly; CI keeps using Fake.

**Blocked by:** 02, 04

**Status:** ready-for-agent

- [ ] HTTP client respects Settings URL + model
- [ ] Down/unreachable Ollama → error, no fake-success draft
- [ ] No tokens in prompts; tests stay on Fake
