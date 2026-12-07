# 05: Shared Obsidian Avatar/Logo Component Across All 5 Hub Surfaces

**What to build:** Replace scattered monogram boxes with one shared Obsidian Craft avatar/logo rendering helper and wire it across all 5 Hub surfaces:
- Add `AvatarShape` (`Circle` for **Person**s → `rounded_full()`, `Squircle` for Teams & **Channel**s → `rounded_md()` / `6px` radius) and surface tokens in `crates/xbabel-app/src/surface/`.
- Implement a shared GPUI helper rendering the real image (`img(PathBuf::from(path)).object_fit(ObjectFit::Cover)` with matching clip radius and subtle hairline border) when `image: Some(path)` exists on disk (or valid URL), and cleanly falling back to the styled Obsidian monogram circle/squircle when `None`.
- Wire the shared helper into all 5 Hub surfaces:
  1. **Chats & Groups** (`crates/xbabel-app/src/ui_calendar/chat_list_column.rs` + chat header & message sender rows)
  2. **Channels** (Team header & Channel entries using `AvatarShape::Squircle`)
  3. **People** (`crates/xbabel-app/src/ui_people.rs` list & detail view)
  4. **Today** (`crates/xbabel-app/src/ui_calendar/today.rs` unread rows)
  5. **Call Cockpit** (`crates/xbabel-app/src/ui_call_cockpit/media.rs` camera-off remote tiles & compact participant chips)

**Blocked by:** 04

**Status:** ready-for-agent

**Touches:** `crates/xbabel-app/src/surface/`, `crates/xbabel-app/src/ui_calendar/`, `crates/xbabel-app/src/ui_people.rs`, `crates/xbabel-app/src/ui_call_cockpit/media.rs`

- [ ] Unit tests in `surface` verify `AvatarShape::Circle` vs `AvatarShape::Squircle` geometry/radius tokens and helper resolution (real image path vs monogram fallback).
- [ ] All 5 Hub surfaces (`ui_calendar/`, `ui_people.rs`, `ui_call_cockpit/media.rs`) render real avatars/team logos through the shared Obsidian component with `Circle` for **Person**s and `Squircle` for Teams/**Channel**s.
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.
