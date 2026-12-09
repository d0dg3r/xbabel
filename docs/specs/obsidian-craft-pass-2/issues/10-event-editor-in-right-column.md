# 10: Event editor in the right column

**What to build:** The calendar's right column has two modes, inspector and editor. «+ New event» and «Edit event» switch it to editor mode; the grid stays visible and the calendar header keeps its height and style. Save and Cancel return to the inspector of the saved or previously selected **UnifiedEvent**. The date is picked with a mini month instead of ISO free text. A new **UnifiedEvent** shows its target **CalendarSource**, preselected with the default **CalendarSource** of the active **Context**, and the user can change it.

**Blocked by:** 09

**Status:** ready-for-agent

**Touches:** `crates/xbabel-app/src/ui_calendar/center.rs`, `crates/xbabel-app/src/ui_calendar/grids.rs`, the inspector sibling of ticket 08, the calendar controller

- [ ] **Hub** (right column mode): inspector by default; editor after «+ New event» or «Edit event»; inspector again after Save or Cancel, on the saved or previously selected **UnifiedEvent**.
- [ ] **Hub** (target source): a new **UnifiedEvent** preselects the default **CalendarSource** of the active **Context**; the choice lists only writable, enabled **CalendarSource**s.
- [ ] **Hub** (date): the editor's date comes from the mini month selection, never from parsed free text.
- [ ] The center file keeps rendering the grid in editor mode; the right column renders the editor, the mini month, and the target **CalendarSource** choice.
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.
