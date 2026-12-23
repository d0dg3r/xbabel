# 14: Dependency updates from upstream

**What to build:** The lockfile holds at least the versions upstream moved to because of advisories.

**Blocked by:** None (can start immediately)

**Touches:** `Cargo.lock`

**Status:** done

**Upstream:** `72974cdc`

Seven of the twelve crates are already at that version. Five are older:

| Crate | Ours | Upstream |
| --- | --- | --- |
| `serde`, `serde_core`, `serde_derive` | 1.0.229 | 1.0.230 |
| `serde_json` | 1.0.154 | 1.0.157 |
| `tokio` | 1.54.1 | 1.54.2 |

- [x] The five crates are at least at the upstream version. Only they and what they require change.
- [x] An advisory check of the whole lockfile (`cargo audit`) runs once. Its result, and which of the five had an advisory, goes under Comments. Other findings are listed there, not fixed here.
- [x] `./scripts/quality-gate.sh` is green.

## Comments

`cargo audit` 0.23.0 on the whole lockfile, 2026-12-23:

- Of the five, only `serde_json` had advisories: RUSTSEC-2026-0649, RUSTSEC-2026-0650, RUSTSEC-2026-0659. All three are gone at 1.0.157. The three `serde` crates were yanked at 1.0.229. `tokio` 1.54.1 had none.
- Open, not fixed here: `matrix-sdk` 0.20.0 (RUSTSEC-2026-0703, RUSTSEC-2026-0704) and `matrix-sdk-crypto` 0.20.0 (RUSTSEC-2026-0699, -0700, -0701, -0702). 0.20.1 fixes all six. RUSTSEC-2026-0704: messages can go out unencrypted in a newly created encrypted room.
- Unsound: `lexical-core` 0.7.6 (RUSTSEC-2023-0086).
- No longer maintained: `chrono`, `chrono-tz`, `derivative`, `instant`, `paste`, `rustls-pemfile`, `rustybuzz`, `ttf-parser`, `zbus_names`, `zvariant`, `zvariant_derive`.
- `cargo update` also moved some `windows-sys` edges of other crates. Those are left as they were.
- 2026-12-23 (agent, `fix/matrix-sdk-0-20-1`): follow-up outside this ticket, asked for by the owner. `matrix-sdk` and its six sibling crates are at 0.20.1, which closes RUSTSEC-2026-0699 to -0704. `cargo audit` then lists no vulnerability, only 15 allowed warnings (unmaintained crates, and `lexical-core` 0.7.6 as unsound).
