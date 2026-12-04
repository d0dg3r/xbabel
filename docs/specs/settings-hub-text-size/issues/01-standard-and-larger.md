# 01: Standard and Larger

**What to build:** The existing Hub card «Sprache & Darstellung» offers **HubTextSize** with two steps. «Standard» keeps title, body, and meta at 20, 14, and 12 px. «Grösser» draws them at 22, 16, and 14. The choice applies immediately, with no save button and no second filled gold button. The active step is marked, and choosing it again writes nothing. A missing or unknown stored value is «Standard». A saved choice returns on the next launch. Changing the **InterfaceLanguage** leaves the step, and changing the step leaves the **InterfaceLanguage**. The operating system's text size is not an input. Search for «Schriftgrösse» while German is active, or "Text size" while English is active, hits this field, opens the Hub area, and marks it. The card title stays. The window, the rail width, and the column widths are not part of the choice.

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-store/src/config.rs`, `crates/xbabel-app/src/surface.rs`, `crates/xbabel-app/src/controller/settings_areas.rs`, `crates/xbabel-app/src/controller/settings_studio.rs`, `crates/xbabel-app/src/ui_settings.rs`

**Status:** ready-for-agent

- [ ] The **Hub** reports «Standard» and the sizes 20, 14, and 12 when no **HubTextSize** is stored. Setting «Grösser» reports 22, 16, and 14 and the configuration holds that step. Setting «Standard» again restores 20, 14, and 12.
- [ ] Choosing the step that is already active leaves the configuration unchanged. A missing value and an unknown stored value both resolve to «Standard». A saved «Grösser» is still «Grösser» on the next boot.
- [ ] The control copy is «Schriftgrösse», «Standard», and «Grösser» in German, and "Text size", "Standard", and "Larger" in English. Changing the **InterfaceLanguage** leaves **HubTextSize**. Changing **HubTextSize** leaves the **InterfaceLanguage**.
- [ ] Search matches «Schriftgrösse» only while German is active and "Text size" only while English is active. Choosing that hit opens the Hub area and marks the field.
- [ ] Headless test on `HubController` for each checkbox above.
