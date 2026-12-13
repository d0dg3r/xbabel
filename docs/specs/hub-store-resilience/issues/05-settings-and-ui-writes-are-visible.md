# 05: Failed Settings and UI writes are visible

**What to build:** The **Settings** pages, studio cards, call cockpit and shell no longer drop the result of `hub.set_…`/`persist_config`/store writes (audit A8). A failure shows in the **Settings** status line (in **Settings**) or the shell status line (elsewhere) and leaves an error **DiagnosticEvent**. The guardrail from 04 covers UI files too. See [spec](../spec.md).

**Blocked by:** 04

**Touches:** `crates/xbabel-app/src/ui_settings/pages.rs`, `crates/xbabel-app/src/ui_settings/studio_cards.rs`, `crates/xbabel-app/src/ui_settings/accounts.rs`, `crates/xbabel-app/src/ui_settings/mod.rs`, `crates/xbabel-app/src/ui_call_cockpit/widgets.rs`, `crates/xbabel-app/src/ui_call_cockpit/mod.rs`, `crates/xbabel-app/src/ui_call_cockpit/media.rs`, `crates/xbabel-app/src/main.rs`, `crates/xbabel-app/src/controller/store_failure.rs`, `scripts/check-agent-guardrails.sh`

**Status:** done

- [x] `HubController`: a **Settings** setter whose `persist_config` fails (configuration path in a read-only directory) returns the error, leaves an error **DiagnosticEvent**, and the shown **Settings** message names the failure in the active **InterfaceLanguage**.
- [x] `ui_settings/*.rs`, `ui_call_cockpit/*.rs`, `main.rs`: no `let _ =` on a `hub.set_…`, `persist_config` or store write remains outside the allowlist; each call site hands the error to the **Settings** status line or to the controller's failure path.
- [x] Guardrail: the check from 04 also scans `crates/xbabel-app/src/ui_*` and `main.rs` for `let _ = …hub.set_…`/`persist_config`, and passes on the tree after this ticket.

## Comments

- 2026-12-13: Done. Views hand a write result to `XbabelHubView::show_write` (`ui_stage.rs`), which puts `HubController::settings_write_failed` into the shell status line; the **Settings** header now shows that line too (`ui_settings/studio.rs`). 26 sites in `ui_settings/*`, `ui_call_cockpit/{dial,media}.rs`, `ui_calendar/*` and `main.rs` were changed. Setters reached through a `hub` parameter (cockpit widget close/move) and every other configuration write go through `persist_config`, which records the failure and queues the shell line. Allowlisted: the typing indicator (a **Provider** signal) and `save_directory_person` (returns `false` for a duplicate; its cache write is noted in the controller). Tests: `a_settings_setter_whose_config_write_fails_…` (configuration path under a plain file, because the tests run as root and a read-only directory would not refuse) and the source wiring test `ui_settings_shows_the_status_line_and_its_writes_reach_it` (RED: no status line in the header).
