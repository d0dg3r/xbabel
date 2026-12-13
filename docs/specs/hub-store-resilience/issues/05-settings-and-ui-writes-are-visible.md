# 05: Failed Settings and UI writes are visible

**What to build:** The **Settings** pages, studio cards, call cockpit and shell no longer drop the result of `hub.set_…`/`persist_config`/store writes (audit A8). A failure shows in the **Settings** status line (in **Settings**) or the shell status line (elsewhere) and leaves an error **DiagnosticEvent**. The guardrail from 04 covers UI files too. See [spec](../spec.md).

**Blocked by:** 04

**Touches:** `crates/xbabel-app/src/ui_settings/pages.rs`, `crates/xbabel-app/src/ui_settings/studio_cards.rs`, `crates/xbabel-app/src/ui_settings/accounts.rs`, `crates/xbabel-app/src/ui_settings/mod.rs`, `crates/xbabel-app/src/ui_call_cockpit/widgets.rs`, `crates/xbabel-app/src/ui_call_cockpit/mod.rs`, `crates/xbabel-app/src/ui_call_cockpit/media.rs`, `crates/xbabel-app/src/main.rs`, `crates/xbabel-app/src/controller/store_failure.rs`, `scripts/check-agent-guardrails.sh`

**Status:** ready-for-agent

- [ ] `HubController`: a **Settings** setter whose `persist_config` fails (configuration path in a read-only directory) returns the error, leaves an error **DiagnosticEvent**, and the shown **Settings** message names the failure in the active **InterfaceLanguage**.
- [ ] `ui_settings/*.rs`, `ui_call_cockpit/*.rs`, `main.rs`: no `let _ =` on a `hub.set_…`, `persist_config` or store write remains outside the allowlist; each call site hands the error to the **Settings** status line or to the controller's failure path.
- [ ] Guardrail: the check from 04 also scans `crates/xbabel-app/src/ui_*` and `main.rs` for `let _ = …hub.set_…`/`persist_config`, and passes on the tree after this ticket.
