# 02: Diagnostics keep the host, not the path, query or e-mail

**What to build:** `redact_text` on every **DiagnosticEvent** and on the status-error line; the `log` bridge keeps only the Hub's and the Teams Engine's crates. See [spec](../spec.md).

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-core/src/diagnostics.rs`, `crates/xbabel-app/src/controller/chats/status_error.rs`

**Status:** done

- [x] `redact_text`: a URL keeps scheme, host and port; path and query become `/…`; an e-mail address becomes `<email>`.
- [x] `record`: the written line is redacted.
- [x] `log_target_kept`: `xbabel*`, `session`, `chatsvc`, `calling`, `libwebrtc` pass; `hyper`, `reqwest`, `rustls`, `matrix_sdk` do not.
- [x] `HubController`: the logged status-error line is redacted.

## Comments

- 2026-12-14: RED against stubs and the old status-error line. A 300-character cut was dropped while going GREEN, because the rotation tests keep megabyte lines whole on purpose. `libwebrtc` joined the allowlist because the existing bridge tests log through it.
