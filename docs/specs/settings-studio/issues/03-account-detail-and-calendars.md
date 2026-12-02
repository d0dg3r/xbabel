# 03: Account detail studio & CalendarSources

**What to build:** Selecting an **Account** in the Master list opens the right studio pane on that **Account**'s detail card: **Provider** badge, title, **Context**, live **Session** status, capability pills, security/session line, and **Provider**-appropriate actions (open Teams window, headless start, probe, stop, sync, remove). Sync and auth failures appear as a human sentence in the active **InterfaceLanguage** via the shown-message path — never as raw JSON. All **CalendarSource**s belonging to that **Account** sit in the same pane with color swatches, writable/read-only labels, default-calendar badges for **Work** / **Personal**, and enable switches.

**Blocked by:** 02: Settings sub-nav & grouped Account list

**Status:** ready-for-agent

- [ ] **Hub** tracks the selected **Account** in **Settings** and exposes its detail model (status, capabilities, security/session line, actions, owned **CalendarSource** rows with default flags).
- [ ] **Hub** surfaces **Account** sync/auth failures as a localised sentence through the shown-message path; raw JSON or HTTP bodies never appear in the banner.
- [ ] Selecting an **Account** in the Master list opens the detail studio; its **CalendarSource**s render with color, access label, default badge, and enable switch.
- [ ] **Provider**-appropriate actions (Teams window / headless / probe / stop, sync, remove) remain reachable from the detail card.
