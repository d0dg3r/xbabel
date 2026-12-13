# 02: Hangup and reject always end the Call locally

**What to build:** `hangup_call` and `reject_call` end the **Call** in the **Hub** even when the **Provider** fails or is missing, and return the error. Views show the error in the status line instead of dropping it, and a guardrail rejects a new dropped result (audit A10). See [spec](../spec.md).

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-app/src/controller/call.rs`, `crates/xbabel-app/src/main.rs`, `crates/xbabel-app/src/ui_calendar/today_slot.rs`, `crates/xbabel-app/src/ui_calendar/calls.rs`, `crates/xbabel-app/src/ui_call_cockpit/*`, `scripts/check-agent-guardrails.sh`

**Status:** ready-for-agent

- [ ] `HubController`: when the **Provider**'s `hangup` fails, `hangup_call` returns the error, and the **Call** banner and the active **Call** are gone.
- [ ] `HubController`: when no **Call** **Provider** is attached for the **Account**, `hangup_call` still ends the **Call** locally.
- [ ] `HubController`: when the **Provider**'s `reject` fails, `reject_call` returns the error and the incoming ring is gone.
- [ ] `ui_*.rs` + `main.rs`: no view drops the result of `hangup_call`/`reject_call`; each shows the error in the status line.
- [ ] Guardrail: `scripts/check-agent-guardrails.sh` fails on a new `let _ = …hangup_call(` or `…reject_call(` in `crates/xbabel-app/src`.
