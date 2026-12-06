# 05: Companion Widget Mini-Dock Icons & Content Polish

**What to build:** Replace alpha text chrome and polish the three companion widgets (`In-Call-Chat`, `Kalender`, `Mails`) in `crates/xbabel-app/src/ui_call_cockpit.rs` and `crates/xbabel-app/src/controller/call_cockpit.rs`:
- **Widget headers:** Show a Lucide widget icon (`message-square`, `calendar`, `mail`) + title (with peer name subtitle in 1:1 calls) and hover-only `grip-vertical` drag indicator on the left; on the right, replace `Unten`, `Rechts ↑`, `Rechts ↓`, and `-` with a compact 3-button schematic mini-dock segment (`dock-bottom`, `dock-right-top`, `dock-right-bottom`, active slot in Champagne tint) and an `×` close icon. Preserve drag-and-drop slot swapping.
- **In-Call-Chat body:** Render call lifecycle/system events as dimmed horizontal timeline lines, chat messages in compact Pro-Stream style (own messages with subtle Champagne wash, deleted messages muted/italic), and a framed Obsidian composer input with a Champagne `send` icon button.
- **Kalender & Mails bodies:** Hide the redundant `Participant:` switcher row when there is only 1 remote participant (keep it for 2+ participants); style free calendar slots with `clock` and `calendar-plus` icons (replacing text `Pick`) and `+ Termin` action; style the missing-mail-identity state as a calm centered icon empty state.

**Blocked by:** 01, 02

**Status:** ready-for-agent

**Touches:** `crates/xbabel-app/src/ui_call_cockpit.rs`, `crates/xbabel-app/src/controller/call_cockpit.rs`, `crates/xbabel-app/src/surface.rs`

- [ ] Hub-seam tests verify that 1:1 calls suppress the participant-chip switcher row in `Kalender` and `Mails` while 2+ participant calls keep it, and that slot-icon clicks move/swap widgets identically to the previous `CockpitSlot` actions.
- [ ] `crates/xbabel-app/src/ui_call_cockpit.rs` renders the Lucide widget icons, 3-icon schematic mini-dock segment, `×` close button, Pro-Stream chat with framed `send`-icon composer, icon-polished calendar slots, and calm mail empty state.
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.
