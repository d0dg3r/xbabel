# 06: The `palette` screen state

**What to build:** The screen state `palette` opens the command palette with the query «Anna» already typed and its hits shown. The palette's open state belongs to the shell, so the controller holds a pending palette query; the shell reads it once at start, opens the palette with that query, and the controller clears it. The state exists in every build, because it shows only seeded data. See [spec](../spec.md).

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-app/src/controller/screen_state.rs`, `crates/xbabel-app/src/controller/palette.rs`, `crates/xbabel-app/src/ui_palette.rs`, `crates/xbabel-app/src/main.rs`

**Status:** ready-for-agent

- [ ] After `palette` is applied, `HubController` holds the pending palette query «Anna». Tested on `HubController`.
- [ ] Taking the pending query returns «Anna» once; a second take returns nothing. Tested on `HubController`.
- [ ] With a seeded **Person** Anna, the palette search for the pending query returns Anna as a **Person**. Tested on `HubController`.
- [ ] Applying `palette` writes nothing to the configuration or the store. Tested on `HubController`.
- [ ] `main.rs` and `ui_palette.rs` take the pending query at start and open the palette with it; without a pending query the palette stays closed as today. The test stays red until those files call the controller method.
- [ ] The round-trip test of screen-state names lists `palette`; the profile README lists it.
