# 02: Hangup and reject always end the Call locally

**What to build:** `hangup_call` and `reject_call` end the **Call** in the **Hub** even when the **Provider** fails or is missing, and return the error. The **Hub** also queues the failure as a notice the shell tick shows in the status line, so every view path (Today slot, calls list, cockpit dock, compact bar) shows it, including those that only hold the `HubController` (audit A10). See [spec](../spec.md).

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-app/src/controller/call.rs`, `crates/xbabel-app/src/ui_stage.rs`, copy catalog

**Status:** ready-for-agent

- [ ] `HubController`: when the **Provider**'s `hangup` fails, `hangup_call` returns the error, and the **Call** banner and the active **Call** are gone.
- [ ] `HubController`: when no **Call** **Provider** is attached for the **Account**, `hangup_call` still ends the **Call** locally.
- [ ] `HubController`: when the **Provider**'s `reject` fails, `reject_call` returns the error and the incoming ring is gone.
- [ ] `HubController` + shell: after a failed hangup or reject, the function the shell tick calls (`ui_stage::poll_meeting_notice`) returns a line naming the failure in the active **InterfaceLanguage**, once.
