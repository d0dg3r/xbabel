# 01: Look for Edge and Vivaldi

**What to build:** Add Microsoft Edge and Vivaldi to the Chromium-family browsers the **Hub** looks for, after Chromium, Chrome and Brave. See [spec](../spec.md).

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-core/src/cdp.rs`, `README.md`

**Status:** done

- [x] `CHROMIUM_BINARIES` with Edge and Vivaldi at the end; `first_present_binary` picks the first installed one.
- [x] README names the five browsers.

## Comments

Done. `crates/xbabel-core/tests/chromium_binaries.rs`, RED against the old list. Not checked live: a Teams **Session** and a **MeetingStage** on a machine with only Edge or only Vivaldi installed.
