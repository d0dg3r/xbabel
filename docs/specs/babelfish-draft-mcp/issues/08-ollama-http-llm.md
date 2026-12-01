# 08: OllamaHttpLlm Live-Polish

**What to build:** `OllamaHttpLlm` talks to the configured local Ollama base URL/model; failures surface honestly; CI keeps using Fake.

**Blocked by:** 02, 04

**Status:** done

- [x] HTTP client respects Settings URL + model
- [x] Down/unreachable Ollama → error, no fake-success draft
- [x] No tokens in prompts; tests stay on Fake
