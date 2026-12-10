# 25: Teams-Sessions row keeps its buttons inside the card

**What to build:** In **Settings** → **Account**s, the Teams-Sessions row places the label («Beispiel AG · Active (no window)» plus the profile line) and five actions (Open window, Stop, No window, Check session, Delete account) in one non-wrapping row. At normal window width the actions overflow the card and are cut off («No windo…», «Ohne F…»). Instead, the actions wrap onto a second line below the label (or into a row of their own) and stay inside the card in both languages. Use the same action-row layout as the **Account** card above it, which already wraps «Sync now / Toggle enable / Delete account» onto a second line. Found by ticket 14's second screenshot run.

**Blocked by:** None

**Status:** ready-for-agent

**Touches:** `crates/xbabel-app/src/ui_settings/studio.rs`, `crates/xbabel-app/src/surface/settings.rs` (if a measure is needed)

- [ ] **`surface`** (if the fix needs a measure): the Teams-Sessions action row wraps; its geometry comes from `surface`, not from literals in `studio.rs`.
- [ ] `ui_settings/studio.rs` draws the Teams-Sessions actions in a wrapping row below the label, like the **Account** card's action row (shell test in the repo's source-scan style).
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.

## Comments
