# 19: Palette header spacing and card fallback without an id

**What to build:** Two screen defects that no ticket owned and that would fail ticket 14's evidence check. (1) In a German **Hub** the command palette title «Befehlspalette & Offline-Suche» runs straight into the key hint «↑/↓ navigieren · Enter ausführen · Esc schliessen» with no gap (`ui_palette.rs` header row; sweep `30-palette-de.png`; English fits). The header keeps a fixed minimum gap between title and key hint, and the key hint gives way (truncates) before it touches the title. (2) An adaptive card whose summary is empty renders `format!("Card · {card_id}")` in the **Conversation** stream (`ui_calendar/chat_thread.rs`), which puts a raw id and an English word on screen. It shows a localized «Karte» / «Card» without the id instead. Found by the screenshot sweep and the review fix after tickets 01–11.

**Blocked by:** None

**Status:** ready-for-agent

**Touches:** `crates/xbabel-app/src/ui_palette.rs`, a `surface` sibling for the palette header geometry (`crates/xbabel-app/src/surface/mod.rs` is near its ceiling), `crates/xbabel-app/src/ui_calendar/chat_thread.rs`, `crates/xbabel-app/src/controller/catalog/conversation_view.rs`

- [ ] **`surface`**: the palette header has a minimum gap between title and key hint, and the key hint is the element that shrinks/truncates.
- [ ] `crates/xbabel-app/src/ui_palette.rs` renders the header with that gap and truncation (shell test in the source-scan style of `controller/tests/calendar_shell.rs`).
- [ ] **Hub** (card fallback): an adaptive card with an empty summary yields «Karte» in German and «Card» in English, never its id.
- [ ] `crates/xbabel-app/src/ui_calendar/chat_thread.rs` renders the Hub fallback instead of `Card · {card_id}` (shell test).
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.
