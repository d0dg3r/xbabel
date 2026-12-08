# 03: The Account card's actions wrap below the header

**What to build:** On the **Settings** detail card, the actions (and the removal question and re-authentication form) leave the header row and sit on their own row below it. That row wraps when the card is narrow. The header keeps badge, name, **Context**, and status.

**Blocked by:** none

**Touches:** `crates/xbabel-app/src/ui_settings/accounts.rs`

**Status:** ready-for-agent

- [ ] Shell: no action is clipped by the card's right edge in a **Settings** window of 1200 px width; checked by hand in a running **Hub**.
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.
