# 01: Import Teams Engine source tree

**What to build:** The Teams library crates `session`, `chatsvc`, and `calling`, plus the WebRTC and DeepFilter vendor trees (including required model assets, excluding build artefacts), live under the in-tree Teams Engine vendor area with NOTICE/license copies and the import SHA recorded. Sibling paths may still be the active build wiring until ticket 02.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] Provider: `session`, `chatsvc`, and `calling` source trees exist under the in-tree Teams Engine vendor area (clean source + assets only).
- [ ] Provider: WebRTC and DeepFilter vendor trees required by `calling` exist in that same vendor area with model assets included.
- [ ] Provider: NOTICE / license texts and the import SHA are present for provenance (allowlisted location).
- [ ] Headless verification at the Provider/vendor seam each checkbox names (tree presence + SHA/NOTICE, not Hub UI).
