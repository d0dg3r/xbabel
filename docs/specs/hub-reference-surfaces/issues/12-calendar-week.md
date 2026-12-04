# 12: Calendar week

**What to build:** The calendar section shows a mini-month, the **CalendarSource** list, a seven-day grid, and a today line in gold. Each **UnifiedEvent** keeps its **CalendarSource** color. Day boundaries follow the **Hub** time zone from Sync. A **MeetingStage** stays the provider's page.

**Blocked by:** 02: Message bubbles, 03: CodeBlock from Teams, 05: Chats list row, 09: Settings sync

**Touches:** `crates/xbabel-app/src/surface.rs`, `crates/xbabel-app/src/ui_calendar.rs`, `crates/xbabel-app/src/controller/mod.rs`

**Status:** ready-for-agent

- [ ] The **Hub** reports the calendar stage as a mini-month, the **CalendarSource** list, and a seven-day grid whose day boundaries follow the **Hub** time zone. An empty time zone uses the operating system's zone. A **UnifiedEvent** keeps its **CalendarSource** color.
- [ ] The **surface** seam reports a seven-day grid token and a today line in gold. That gold is not the filled gold role. A **CalendarSource** color is a source color, not a chrome role.
- [ ] Opening the calendar does not restyle a **MeetingStage**, and it does not change the Chats message side or a **CodeBlock**.
- [ ] Headless test on `HubController` for the stage, the zone, and the event color. Headless test on the **surface** seam for the grid token and the today line.
