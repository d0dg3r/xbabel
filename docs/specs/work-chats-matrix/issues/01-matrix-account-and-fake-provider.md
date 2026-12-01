# 01: Matrix Account + Fake ChatProvider

**What to build:** Settings/Hub can add one or more Matrix **Account**s (homeserver URL, MXID, device id, **Context**). Access token lives only in the OS keyring. A fake `ChatProvider` attaches so the Hub can see Session health for that **Account** without a live homeserver.

**Blocked by:** None (can start immediately)

**Status:** done

- [x] Multiple Matrix **Account**s of the same kind can be stored with `#[serde(default)]` config and keyring secrets (never in `config.toml`).
- [x] MXID + device id + homeserver URL persist in config; access token only via `SecretStore`.
- [x] Adding an account attaches a `ChatProvider` (fake in tests) for that **Account**.
- [x] `xbabel-matrix` crate exists (secret key + fake provider) toward ADR-0009 without owning live sync yet.
