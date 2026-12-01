# 05: Settings UI + live restore_session polish

**What to build:** Settings onboarding can add a Matrix **Account** (like CardDAV/IMAP). Live path restores `matrix-sdk` session from keyring token + config MXID/device id.

**Blocked by:** 01 — Matrix Account + Fake ChatProvider

**Status:** done

- [x] Settings preset collects homeserver, MXID, device id, token; token never written to `config.toml`.
- [x] Live restore uses Spike E mapping (`prepare_restore_session`); CI stays on fakes.
- [x] Enable/disable Matrix **Account** like other sources.
