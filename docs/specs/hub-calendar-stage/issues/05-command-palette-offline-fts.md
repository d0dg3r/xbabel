# 05: Ctrl+K Command Palette & Offline FTS5 Search

**What to build:** Add the keyboard-driven `Ctrl+K` command palette backed by SQLite FTS5 to search cached **`UnifiedEvent`**s offline, jump directly to any event in the calendar/inspector, and execute quick actions (*New Event*, *Join Next Meeting*, *Switch Context*, *Sync Now*).

**Blocked by:** 01, 03, 04

**Status:** ready-for-agent

- [ ] Pressing `Ctrl+K` opens the command palette overlay from any view and focuses the search input immediately.
- [ ] Typing filters cached **`UnifiedEvent`**s via SQLite FTS5 offline and ranks matching events alongside quick commands.
- [ ] Selecting an event jumps the calendar date/view to that event and opens it in the right inspector panel; selecting a quick command executes it directly.
- [ ] `HubController` command-palette tests verify FTS5 search ranking, **Context** awareness, and action dispatch without requiring a GUI window.
