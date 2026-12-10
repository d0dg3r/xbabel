# 23: German palette key hint fits

**What to build:** Since ticket 19, the command palette header keeps a 16 px gap and truncates the key hint, as intended. At the palette's width, though, the German hint loses its last word («↑/↓ navigieren · Enter ausführen · Esc schli…»). In both languages, the full key hint fits next to the title at the palette's normal width. Shorter catalog wording, a second header line, or a wider palette all count, as long as the `surface` geometry stays the single source. Truncation stays as the fallback for very narrow windows. Found by ticket 14's screenshot run.

**Blocked by:** None

**Status:** done

**Touches:** `crates/xbabel-app/src/surface/chrome.rs`, `crates/xbabel-app/src/ui_palette.rs`, the palette catalog under `crates/xbabel-app/src/controller/interface_language/`

- [x] **Hub** or **`surface`** (whichever owns the fix): at the palette's normal width, the German and the English title plus key hint fit without truncation. A test states the measure or wording it relies on.
- [x] `ui_palette.rs` draws the result (shell test).
- [x] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.

## Comments

- 2026-12-10: Fix is a wider palette card (580 → 660 px), with card width, padding, icon, icon gap and both type sizes moved into `surface::palette_header()`. Measure: `surface::palette_header_fits` estimates 0.6 em per character for the title (14 px) and the key hint (11 px, JetBrains Mono advance), plus icon 15 px, icon gap 8 px and the 16 px gap, against the card width minus 2 × 16 px padding. German needs ≈614 of 628 px, English ≈585. The truncation from ticket 19 stays as the fallback. Tests: `german_palette_title_and_key_hint_fit_the_palette_header_untruncated` (red at 580 px), `english_palette_title_and_key_hint_fit_the_palette_header_untruncated` (green on first run, added as a lock), `palette_shell_draws_the_card_at_the_surface_width_and_padding`, `palette_header_shell_draws_title_and_key_hint_at_the_measured_sizes` (both red first).
