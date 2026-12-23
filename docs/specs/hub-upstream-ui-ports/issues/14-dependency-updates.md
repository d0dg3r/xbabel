# 14: Dependency updates from upstream

**What to build:** The lockfile holds at least the versions upstream moved to because of advisories.

**Blocked by:** None (can start immediately)

**Touches:** `Cargo.lock`

**Status:** ready-for-agent

**Upstream:** `72974cdc`

Seven of the twelve crates are already at that version. Five are older:

| Crate | Ours | Upstream |
| --- | --- | --- |
| `serde`, `serde_core`, `serde_derive` | 1.0.229 | 1.0.230 |
| `serde_json` | 1.0.154 | 1.0.157 |
| `tokio` | 1.54.1 | 1.54.2 |

- [ ] The five crates are at least at the upstream version. Only they and what they require change.
- [ ] An advisory check of the whole lockfile (`cargo audit`) runs once. Its result, and which of the five had an advisory, goes under Comments. Other findings are listed there, not fixed here.
- [ ] `./scripts/quality-gate.sh` is green.
