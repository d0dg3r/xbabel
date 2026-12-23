# 01: SIP is a preview

**What to build:** FEATURES.md and README call SIP a preview without network and audio; the **Hub** shows that line on the Call card while a SIP **Account** is set up (C1). See [spec](../spec.md).

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-app/src/controller/dial.rs`, `crates/xbabel-app/src/ui_calendar/calls.rs`, `docs/FEATURES.md`, `README.md`

**Status:** done

- [x] `HubController::sip_preview_note`: German and English line with a SIP endpoint, `None` without.
- [x] `ui_calendar/calls.rs`: the Call card draws it.
- [x] FEATURES.md and README say preview, without network and audio.

## Comments

Done. `HubController::sip_preview_note` (German «SIP ist eine Vorschau: ohne Netz und ohne Ton», English «SIP is a preview: no network and no audio») while a SIP endpoint is set up; the Call card in `ui_calendar/calls.rs` draws it. FEATURES.md and README say preview. Test in `controller/claims_match_tests.rs`, RED against a stub that said `None`.
