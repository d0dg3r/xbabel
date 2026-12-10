# 06: The `palette` screen state

**What to build:** The screen state `palette` opens the command palette with the query «Anna» already typed and its hits shown. The palette's open state belongs to the shell, so the controller holds a pending palette query; the shell reads it once at start, opens the palette with that query, and the controller clears it. The state exists in every build, because it shows only seeded data. See [spec](../spec.md).

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-app/src/controller/screen_state.rs`, `crates/xbabel-app/src/controller/palette.rs`, `crates/xbabel-app/src/ui_palette.rs`, `crates/xbabel-app/src/main.rs`

**Status:** done

- [x] After `palette` is applied, `HubController` holds the pending palette query «Anna». Tested on `HubController`.
- [x] Taking the pending query returns «Anna» once; a second take returns nothing. Tested on `HubController`.
- [x] With a seeded **Person** Anna, the palette search for the pending query returns Anna as a **Person**. Tested on `HubController`.
- [x] Applying `palette` writes nothing to the configuration or the store. Tested on `HubController`.
- [x] `main.rs` and `ui_palette.rs` take the pending query at start and open the palette with it; without a pending query the palette stays closed as today. The test stays red until those files call the controller method.
- [x] The round-trip test of screen-state names lists `palette`; the profile README lists it.

## Comments

- Done on `ticket-readme-screenshots-06`. Seams: `controller/screen_state.rs` tests (pending query «Anna», gone after one take, the palette search finds Anna as a **Person**, writes nothing, round trip lists `palette`), `controller/tests/palette_shell.rs` (main.rs calls `open_pending_palette` after the view is built; `ui_palette.rs` takes the query once and sets it in the field). The take-once, search and writes-nothing tests passed on their first run: `Option::take` and the existing palette search already gave that behaviour once cycle 1 was green. The shell scan was the red one.
- The controller holds `pending_palette_query` in `controller/mod.rs`; `hold_pending_palette_query` / `take_pending_palette_query` live in `controller/palette.rs`.
- Frozen `main.rs` shrinks 2027 → 2018: the palette query field and its subscription moved to `ui_palette::new_palette_input`. Ceiling updated.
- `palette` exists in every build (it shows seeded data only). The profile README lists it.
