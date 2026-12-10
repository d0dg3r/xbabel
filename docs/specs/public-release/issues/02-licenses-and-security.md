# 02: Licenses and SECURITY

**What to build:** A root `LICENSE` with the MIT text and the line `Copyright (c) 2026 d0dg3r`. The full Apache-2.0 text next to the vendored `libwebrtc` and `webrtc-sys`. A license file for the vendored `imap-proto` with the texts its manifest names (MIT and Apache-2.0). A `SECURITY.md` that asks for vulnerability reports through GitHub's private vulnerability reporting, not by e-mail, and names the supported version (the latest release). The Teams engine NOTICE stays as it is. See [spec](../spec.md).

**Blocked by:** None (can start immediately).

**Touches:** `LICENSE` (new), `SECURITY.md` (new), `vendor/teams-engine/vendor/libwebrtc/`, `vendor/teams-engine/vendor/webrtc-sys/`, `vendor/imap-proto/`

**Status:** ready-for-agent

- [ ] `LICENSE` exists at the root with the MIT text and the copyright line above, matching `license = "MIT"` in the workspace manifest.
- [ ] `libwebrtc` and `webrtc-sys` each ship the full Apache-2.0 text; their existing NOTICE files stay.
- [ ] `vendor/imap-proto` ships the license texts its manifest names.
- [ ] `SECURITY.md` points to private vulnerability reporting and contains no e-mail address.
- [ ] `scripts/check-agent-guardrails.sh` stays green.
