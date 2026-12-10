# 20: No raw account id on Settings

**What to build:** The **Settings** **Account** card, its detail subtitle («Microsoft Teams · Organisation · seed-teams-work») and the Teams-Sessions row show the raw **Account** id (`seed-teams-work`, in real use `teams:org:n`). The source is the `account_id.0.clone()` fallback in the frozen `controller/settings_accounts.rs`. Each of these places shows the **Account**'s name, and below it the **Provider** identity (email, handle, host, or extension) when one is known. When no identity is known yet, the place shows nothing there. It never shows the id. Found by ticket 14's screenshot run.

**Blocked by:** None

**Status:** ready-for-agent

**Touches:** a sibling of `crates/xbabel-app/src/controller/settings_accounts.rs` (frozen, may only shrink), `crates/xbabel-app/src/ui_settings/accounts.rs`, `crates/xbabel-app/src/ui_settings/studio.rs`

- [ ] **Hub** (account identity line): for an **Account** without a known **Provider** identity, the card line, the detail subtitle and the Teams-Sessions row label do not contain the **Account** id. With an identity, they show it.
- [ ] `ui_settings/accounts.rs` and `ui_settings/studio.rs` draw those Hub lines (shell test in the repo's source-scan style).
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.

## Comments
