# 20: No raw account id on Settings

**What to build:** The **Settings** **Account** card, its detail subtitle («Microsoft Teams · Organisation · seed-teams-work») and the Teams-Sessions row show the raw **Account** id (`seed-teams-work`, in real use `teams:org:n`). The source is the `account_id.0.clone()` fallback in the frozen `controller/settings_accounts.rs`. Each of these places shows the **Account**'s name, and below it the **Provider** identity (email, handle, host, or extension) when one is known. When no identity is known yet, the place shows nothing there. It never shows the id. Found by ticket 14's screenshot run.

**Blocked by:** None

**Status:** done

**Touches:** a sibling of `crates/xbabel-app/src/controller/settings_accounts.rs` (frozen, may only shrink), `crates/xbabel-app/src/ui_settings/accounts.rs`, `crates/xbabel-app/src/ui_settings/studio.rs`

- [x] **Hub** (account identity line): for an **Account** without a known **Provider** identity, the card line, the detail subtitle and the Teams-Sessions row label do not contain the **Account** id. With an identity, they show it.
- [x] `ui_settings/accounts.rs` and `ui_settings/studio.rs` draw those Hub lines (shell test in the repo's source-scan style).
- [x] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.

## Comments

- Done on `ticket/obsidian-craft-pass-2-20`. `identity_for_account` moved to `controller/settings_accounts/identity_line.rs` and returns nothing without a known **Provider** identity (`settings_accounts.rs` ceiling 1790 → 1713). The detail subtitle is `SettingsAccountDetail::subtitle()`; the Teams-Sessions row is `HubController::settings_teams_session_label` (name, identity when known, mode). Hub tests in `controller/settings_accounts_tests/identity_line.rs`, shell scans in `controller/tests/settings_shell.rs`.
