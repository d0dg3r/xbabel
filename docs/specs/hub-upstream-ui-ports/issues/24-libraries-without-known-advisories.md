# 24: Libraries without known advisories

**What to build:** The D-Bus, SQLite and XML libraries stand at versions without a known security advisory. See [spec](../spec.md).

**Blocked by:** None (can start immediately)

**Touches:** `Cargo.toml`, `Cargo.lock`, `crates/xbabel-store/Cargo.toml`, `vendor/teams-engine/crates/chatsvc/Cargo.toml`

**Status:** done

**Upstream:** `752df215`, `9dead913`, `a1496751` (D-Bus), `8b0d3c5a` (SQLite), `52688b71` (XML)

- [x] `cargo audit` names no vulnerability for `zbus` and `zvariant`: RUSTSEC-2026-0724, RUSTSEC-2026-0740 and RUSTSEC-2026-0741 are gone. `zbus` 5.19.1 and `zvariant` 5.15.1 need a lockfile update.
- [x] `zbus` 4.4.0 leaves the tree. It comes with a D-Bus secret library below `keyring` 3. Every stored **Account** secret stays readable after the change: a test reads an entry written by the old version, or the owner confirms it once on their machine.
- [x] `rusqlite` stands at 0.44 or later if `matrix-sdk-sqlite` allows it; both share one bundled SQLite. If it does not, the reason stands here.
- [x] `quick-xml` stands at 0.43 or later in the engine.
- [x] The remaining `cargo audit` lines are listed here with a reason each (most say «unmaintained»).

## Comments

- `cargo audit` on 2026-12-31, on the branch of this wave, names the advisories above.
- 2026-12-31, D-Bus: `zbus` 5.19.2 and `zvariant` 5.15.2. `zbus` 4.4.0 was never built. The feature `crypto-rust` of `keyring` 3 only put it into the lockfile. The feature is now set on `dbus-secret-service` itself, the library `keyring` has used all along, in the same version 4.2.0. So every stored secret stays readable, and nobody needs to confirm it.
- `rusqlite` stays at 0.41: `matrix-sdk-sqlite` 0.20.1 asks for 0.41, the newest one (0.21.0) for 0.43, and both share one bundled SQLite. 0.44 has to wait for the Matrix library.
- `cargo audit` names no vulnerability any more. What is left:

| Library | Advisory | Why it stays |
| --- | --- | --- |
| `chrono`, `chrono-tz` | RUSTSEC-2026-0543, -0555, unmaintained | Used everywhere, no fixed version. |
| `zbus_names`, `zvariant`, `zvariant_derive` | RUSTSEC-2026-0370, -0371, -0372, unmaintained | Below `zbus` 5, which the UI toolkit and the engine use. |
| `derivative`, `instant`, `rustls-pemfile`, `rustybuzz`, `ttf-parser` | RUSTSEC-2024-0388, -2024-0384, -2025-0134, -2026-0206, -2026-0192, unmaintained | Below the UI toolkit. |
| `paste` | RUSTSEC-2024-0436, unmaintained | Below the UI toolkit and the camera library. |
| `lexical-core` | RUSTSEC-2023-0086, unsound | Below `imap-proto` of the mail library. |
