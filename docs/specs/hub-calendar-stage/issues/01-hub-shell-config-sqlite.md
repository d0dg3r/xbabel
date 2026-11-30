# 01: Hub Shell, XDG Config, Keyring Seam & SQLite/FTS5 Foundation

**What to build:** Deliver the runnable 3-zone GPUI **Hub** shell backed by XDG `config.toml`, an OS-keyring `SecretStore` seam, and a local SQLite + FTS5 cache so the app boots immediately from cached **`UnifiedEvent`**s with **Context** filtering (*All / Work / Personal*) and an inspector panel.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] SQLite store persists and queries **`UnifiedEvent`**s by time range and supports FTS5 prefix search that stays accurate across upserts.
- [ ] XDG `config.toml` loads sensible defaults when missing, round-trips **Account**s, **`CalendarSource`**s, and **Context** quiet hours, and never stores secrets; `SecretStore` provides both an in-memory test implementation and an OS-keyring implementation.
- [ ] Headless `HubController` boots from SQLite cache, filters **`UnifiedEvent`**s by active **Context**, switches sections/views, and tracks the selected event cleanly.
- [ ] GPUI binary launches the 3-zone **Hub** shell (left rail with xbabel icon & **Context** filter, center calendar list/header, right inspector panel) and supports a non-GUI `--check` smoke flag.
