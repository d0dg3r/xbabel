# 23: German palette key hint fits

**What to build:** Since ticket 19, the command palette header keeps a 16 px gap and truncates the key hint, as intended. At the palette's width, though, the German hint loses its last word («↑/↓ navigieren · Enter ausführen · Esc schli…»). In both languages, the full key hint fits next to the title at the palette's normal width. Shorter catalog wording, a second header line, or a wider palette all count, as long as the `surface` geometry stays the single source. Truncation stays as the fallback for very narrow windows. Found by ticket 14's screenshot run.

**Blocked by:** None

**Status:** ready-for-agent

**Touches:** `crates/xbabel-app/src/surface/chrome.rs`, `crates/xbabel-app/src/ui_palette.rs`, the palette catalog under `crates/xbabel-app/src/controller/interface_language/`

- [ ] **Hub** or **`surface`** (whichever owns the fix): at the palette's normal width, the German and the English title plus key hint fit without truncation. A test states the measure or wording it relies on.
- [ ] `ui_palette.rs` draws the result (shell test).
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.

## Comments
