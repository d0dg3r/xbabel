# 03: Multi-Source Chat List, Triage Filter Tabs, and J/K Keyboard Navigation

**What to build:** Upgrade the **Chats** left list pane (`300px`, `#14181F`) for calm multi-source triage across Teams Org, Teams Personal, Slack, Matrix, and Nextcloud Talk. Add inline search filtering, triage filter tabs (`Alle`, `Ungelesen`, `@Erwähnt`) with live `tabular-nums` counts, circular avatars with presence dot and a 14–15px **Provider** micro-badge anchored to the bottom-right corner, 2px Champagne Gold selected-row indicator, unread Champagne dot, and `J`/`K` keyboard navigation.

**Blocked by:** 01, 02

**Status:** ready-for-agent

**Touches:** `crates/xbabel-app/src/controller/chats.rs`, `crates/xbabel-app/src/surface.rs`, `crates/xbabel-app/src/ui_calendar.rs`

- [ ] `HubController` supports chat triage tabs (`Alle`, `Ungelesen`, `@Erwähnt`) combined with the active **Context** filter and inline text query, returning accurate per-tab counts.
- [ ] `HubController` supports `J`/`K` next/previous **Conversation** selection stepping over the currently filtered list (wrapping cleanly, no-op on empty list).
- [ ] Each list row exposes its **Provider** micro-badge metadata alongside avatar/initials, presence, Direct **Participant** email when known, preview text, and `tabular-nums` timestamp.
- [ ] `render_chats` list pane renders the Obsidian `#14181F` panel, triage tabs, avatar corner **Provider** micro-badges, 2px Champagne active indicator, and `J`/`K` footer hint.
- [ ] `HubController` and `surface` seam tests pass and `./scripts/quality-gate.sh` is green.
