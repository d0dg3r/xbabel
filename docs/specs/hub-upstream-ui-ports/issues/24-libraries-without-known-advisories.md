# 24: Libraries without known advisories

**What to build:** The D-Bus, SQLite and XML libraries stand at versions without a known security advisory. See [spec](../spec.md).

**Blocked by:** None (can start immediately)

**Touches:** `Cargo.toml`, `Cargo.lock`, `crates/xbabel-store/Cargo.toml`, `vendor/teams-engine/crates/chatsvc/Cargo.toml`

**Status:** ready-for-agent

**Upstream:** `752df215`, `9dead913`, `a1496751` (D-Bus), `8b0d3c5a` (SQLite), `52688b71` (XML)

- [ ] `cargo audit` names no vulnerability for `zbus` and `zvariant`: RUSTSEC-2026-0724, RUSTSEC-2026-0740 and RUSTSEC-2026-0741 are gone. `zbus` 5.19.1 and `zvariant` 5.15.1 need a lockfile update.
- [ ] `zbus` 4.4.0 leaves the tree. It comes with a D-Bus secret library below `keyring` 3. Every stored **Account** secret stays readable after the change: a test reads an entry written by the old version, or the owner confirms it once on their machine.
- [ ] `rusqlite` stands at 0.44 or later if `matrix-sdk-sqlite` allows it; both share one bundled SQLite. If it does not, the reason stands here.
- [ ] `quick-xml` stands at 0.43 or later in the engine.
- [ ] The remaining `cargo audit` lines are listed here with a reason each (most say «unmaintained»).

## Comments

- `cargo audit` on 2026-12-31, on the branch of this wave, names the advisories above.
