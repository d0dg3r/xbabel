# 19: Palette header spacing and card fallback without an id

**What to build:** Two screen defects that no ticket owned and that would fail ticket 14's evidence check. (1) In a German **Hub** the command palette title «Befehlspalette & Offline-Suche» runs straight into the key hint «↑/↓ navigieren · Enter ausführen · Esc schliessen» with no gap (`ui_palette.rs` header row; sweep `30-palette-de.png`; English fits). The header keeps a fixed minimum gap between title and key hint, and the key hint gives way (truncates) before it touches the title. (2) An adaptive card whose summary is empty renders `format!("Card · {card_id}")` in the **Conversation** stream (`ui_calendar/chat_thread.rs`), which puts a raw id and an English word on screen. It shows a localized «Karte» / «Card» without the id instead. Found by the screenshot sweep and the review fix after tickets 01–11.

**Blocked by:** None

**Status:** done

**Touches:** `crates/xbabel-app/src/ui_palette.rs`, a `surface` sibling for the palette header geometry (`crates/xbabel-app/src/surface/mod.rs` is near its ceiling), `crates/xbabel-app/src/ui_calendar/chat_thread.rs`, `crates/xbabel-app/src/controller/catalog/conversation_view.rs`

- [x] **`surface`**: the palette header has a minimum gap between title and key hint, and the key hint is the element that shrinks/truncates.
- [x] `crates/xbabel-app/src/ui_palette.rs` renders the header with that gap and truncation (shell test in the source-scan style of `controller/tests/calendar_shell.rs`).
- [x] **Hub** (card fallback): an adaptive card with an empty summary yields «Karte» in German and «Card» in English, never its id.
- [x] `crates/xbabel-app/src/ui_calendar/chat_thread.rs` renders the Hub fallback instead of `Card · {card_id}` (shell test).
- [x] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.

## Comments

- 2026-12-09: Boxes 1–4 green (`palette_header_keeps_a_sixteen_px_gap_between_title_and_key_hint`, `palette_header_key_hint_is_the_part_that_truncates`, `palette_header_shell_keeps_the_surface_gap_between_title_and_key_hint`, `palette_header_shell_truncates_the_key_hint_and_keeps_the_title_whole`, `adaptive_card_without_summary_reads_karte_in_a_german_hub`, `adaptive_card_without_summary_reads_card_in_an_english_hub`, `stream_shell_draws_the_hub_fallback_for_an_adaptive_card_without_summary`). Guardrails green. `quality-gate.sh` is red on the integration tip `3b220d839` itself, outside this ticket: `settings_transcript::tests::ui_settings_draws_transkription_and_main_opens_the_file_chooser` and `settings_transcript::model_files::tests::ui_settings_draws_the_model_buttons_and_the_tick_drives_downloads` expect `cx.prompt_for_paths(` and `view.hub.take_transcript_path(pick, path)` in `main.rs`, which has neither after the main merge. Box 5 stays open until the integration branch fixes that.

**Orchestrator, gate:** the two transcript shell tests now scan `ui_settings/pages.rs`, where the main merge moved `pick_transcript_path`. The quality gate is green on `aec68143d` with this ticket merged.
