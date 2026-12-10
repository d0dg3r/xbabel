# 22: Settings in one language

**What to build:** German **Settings** still shows two English words. The first is the page heading and navigation entry «Accounts». The second is «Stop» in the Teams-Sessions row, right below the card's «Stoppen». In a German **Hub**, both read in German, and the same action has the same verb everywhere. The English **Hub** is unchanged. Found by ticket 14's screenshot run.

**Blocked by:** 21

**Status:** ready-for-agent

**Touches:** `crates/xbabel-app/src/controller/interface_language/` (catalog), `crates/xbabel-app/src/ui_settings/studio.rs`

- [ ] **Hub** (accounts heading): the **Settings** accounts heading and navigation label read in German in a German **Hub** and in English in an English **Hub**.
- [ ] **Hub** (session stop): the Teams-Sessions stop action uses the same catalog verb as the **Account** card's stop action, in both languages.
- [ ] `ui_settings/studio.rs` draws both from the Hub catalog (shell test).
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.

## Comments
