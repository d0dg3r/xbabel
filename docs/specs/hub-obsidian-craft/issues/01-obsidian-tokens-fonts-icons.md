# 01: Obsidian Craft Surface Tokens, Bundled Fonts, and Lucide SVG Icons

**What to build:** Replace the saturated navy/gold palette in `surface.rs` with the **Obsidian Craft** elevation ladder (`#0A0C0F` shell canvas, `#111419` inset workspace, `#14181F` panels, `#191E27` elevated surfaces, `#1E2430` hover, `#242B38` active, `#0E1116` inputs, `#0D1015` code body), hairline RGBA borders (`0.055` / `0.09` / `0.16`), neutral text hierarchy (`#F3F5F8`, `#9BA3B0`, `#636B78`), Champagne Gold (`#D4A84B`) single-commit accent, and desaturated status colors (`#3FB97C`, `#E09F3E`, `#E05D5D`, `#58606E`). Bundle `Inter-Medium.ttf`, `JetBrainsMono-Regular.ttf`, `JetBrainsMono-Medium.ttf`, and the Lucide SVG icons (1.5px stroke) under `assets/` and expose them from `surface.rs` + GPUI font/asset loading.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

**Touches:** `crates/xbabel-app/src/surface.rs`, `crates/xbabel-app/src/main.rs`, `assets/fonts/`, `assets/icons/`

- [ ] `surface.rs` exposes the full Obsidian Craft elevation, hairline border, text, Champagne Gold accent, and desaturated status color roles (no saturated `#091024` / `#16244C` / `#F5C542` chrome roles remaining).
- [ ] Single filled primary commit-or-enter button discipline holds on the front surface using Champagne Gold (`#D4A84B`), with secondary actions staying text/subtle.
- [ ] `Inter-Medium.ttf`, `JetBrainsMono-Regular.ttf`, and `JetBrainsMono-Medium.ttf` ship under `assets/fonts/` (with licenses), are exposed by `surface.rs`, and are loaded at GPUI startup.
- [ ] `surface.rs` exposes the Lucide SVG icon set (rail sections, search, phone, video, mic, inspector, code, attach, sparkles, close) and **Provider** micro-icon descriptors.
- [ ] All unit tests on the `surface` seam pass and `./scripts/quality-gate.sh` is green.
