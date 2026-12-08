# 06: Setting «Jitsi immer in der MeetingStage öffnen»

**What to build:** A **Settings** toggle «Jitsi immer in der MeetingStage öffnen» (English: "Always open Jitsi in the MeetingStage"), off by default and persisted. When on, Smart-Join and the pasted link open every Jitsi meeting in the **MeetingStage** without touching the Jitsi provider.

**Blocked by:** 02, 05

**Touches:** `crates/xbabel-store/src/config.rs`, `crates/xbabel-app/src/controller/settings.rs`, `crates/xbabel-app/src/controller/stage.rs`, `crates/xbabel-app/src/ui_settings/pages.rs`

**Status:** ready-for-agent

- [ ] `xbabel-store` `HubConfig` gets the boolean, defaulting to off when absent from an existing config.
- [ ] **Hub**: a getter and setter pair on `HubController` (pattern `hub_mirror_self_view`) persists it.
- [ ] **Hub**: with the setting on, `join_event_meeting` on a Jitsi event and the pasted-link join open the **MeetingStage** and never call the Jitsi provider; with it off, both join natively.
- [ ] `ui_settings/pages.rs` shows the toggle with bilingual catalog labels next to the other **Call** options; `main.rs` wiring as for the existing toggles.
