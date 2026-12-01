# 02: Crate xbabel-babelfish + BabelfishLlm Fake

**What to build:** New crate `xbabel-babelfish` with `BabelfishLlm` trait and `FakeBabelfishLlm` that turns whitelist thread/event text into a **DraftProposal** written via `DraftStore` (summary / translate shapes).

**Blocked by:** 01

**Status:** ready-for-agent

- [ ] Crate wired in the workspace
- [ ] `FakeBabelfishLlm` produces deterministic draft bodies (no network)
- [ ] Summary/translate helpers write through `DraftStore`
- [ ] CI tests never call live Ollama
