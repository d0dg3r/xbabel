# 01: SIP Account + Register

**What to build:** Settings can add one or more SIP **Account**s (registrar, username, password, **Context**). Passwords live only in the OS keyring. Each enabled account REGISTERs (UDP) via `xbabel-sip` / fake in tests, so the Hub can show registration health without placing a call yet.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] Multiple SIP **Account**s of the same kind can be stored with `#[serde(default)]` config and keyring secrets (never in `config.toml`).
- [ ] Enabling an account triggers REGISTER; disable/remove unregisters; errors surface without wiping other Hub state.
- [ ] Hub tests use a fake registrar/`CallProvider` path; adapter loopback may use `Config::local` style — no live PBX credentials in CI.
- [ ] `xbabel-sip` crate exists and wires toward `CallProvider` / ADR-0008 without owning MeetingStage.
