# 02: Workspace resolves in-tree only

**What to build:** The xbabel workspace members, merged workspace dependencies, and crates.io patches resolve `session` / `chatsvc` / `calling` and the WebRTC vendors only from the in-tree Teams Engine. No Cargo path points at a sibling checkout. A clone without that neighbour compiles the Teams **Provider** stack; Guardrails and the quality gate (or equivalent) pass for this wiring.

**Blocked by:** 01 (Import Teams Engine source tree)

**Status:** ready-for-agent

- [ ] Provider: Workspace and patches reference only in-tree Teams Engine paths for `session`, `chatsvc`, `calling`, and WebRTC / DeepFilter vendors.
- [ ] Provider: With no sibling checkout available, the Teams **Provider** libraries resolve and the quality gate (or the documented equivalent cargo commands) succeeds.
- [ ] Headless test / gate evidence at the workspace–Provider seam each checkbox names.
