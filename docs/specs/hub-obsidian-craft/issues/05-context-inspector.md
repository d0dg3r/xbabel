# 05: Consistent Right Context Inspector (`Ctrl+.`)

**What to build:** Add a toggleable right **Context Inspector** (`304px`, `#14181F`, 1px left hairline border) available next to any open **Conversation** or **Channel** via the header toggle button or `Ctrl+.`. Display the **Participant** profile card (avatar, presence, role, org, email, local time), quick actions (`Anrufen`, `Termin`, `Mail`), upcoming shared **UnifiedEvent**s (with **CalendarSource** color bar), and linked **MailMessage**s (subject, snippet, date).

**Blocked by:** 01, 04

**Status:** ready-for-agent

**Touches:** `crates/xbabel-app/src/controller/chats.rs`, `crates/xbabel-app/src/surface.rs`, `crates/xbabel-app/src/ui_calendar.rs`, `crates/xbabel-app/src/ui_people.rs`

- [ ] `HubController` manages **Context Inspector** open/closed state (toggleable via action and `Ctrl+.`) and projects the active **Conversation**'s **Participant** details, shared **UnifiedEvent**s, and linked **MailMessage**s.
- [ ] Quick actions in the inspector trigger the existing **Hub** flows (place **Call** via the **Conversation**'s **Account**, jump to Calendar, or open mail/person view).
- [ ] `surface.rs` exposes the inspector width (`304px`) and Obsidian `#14181F` / `#191E27` card roles.
- [ ] `render_chats` renders the right **Context Inspector** cleanly without clipping the Pro-Stream at minimum or wide window sizes.
- [ ] `HubController` and `surface` seam tests pass and `./scripts/quality-gate.sh` is green.
