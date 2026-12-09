# 16: Calls heading in German

**What to build:** The **Calls** section heading is «Calls & Meetings» in both **InterfaceLanguage**s (`calls_heading()` in `controller/catalog.rs`, asserted by a test). A German **Hub** shows «Anrufe & Meetings»; the English stays «Calls & Meetings». Found by the screenshot sweep after tickets 01–11; it blocks ticket 14's «no sentence in the wrong **InterfaceLanguage**» check.

**Blocked by:** None

**Status:** ready-for-agent

**Touches:** `crates/xbabel-app/src/controller/catalog.rs` (only shrinks or keeps its length; new copy may go to a catalog sibling)

- [ ] **Hub** (Calls heading): «Anrufe & Meetings» in German, «Calls & Meetings» in English; the existing test that asserts the same string for both languages is changed first (RED), then the copy.
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.
