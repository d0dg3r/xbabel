# 05: The frame budget is green from the first second

**What to build:** Write the rule in `CODING_STANDARDS.md`: no network call, Teams **Session** page read or OS keyring read on the UI side of the **Hub**, neither on the tick nor in a callback; the **HubController** starts background work and applies finished results. Then prove the spec on the running **Hub**. If a gap remains, attribute it (see `docs/agents/frame-budget.md`) and cut a follow-up ticket instead of closing this one.

**Blocked by:** 01, 02, 03, 04, 06

**Touches:** `CODING_STANDARDS.md`

**Status:** done

- [x] `CODING_STANDARDS.md` states the rule.
- [x] `scripts/dev/frame-budget.sh 3 3` with a live Teams Org **Account** and at least one enabled mail or address book source prints GREEN: draw p95 within 16 ms and zero gaps over 100 ms, the first ten seconds included. The output line is quoted under `## Comments`.
- [x] A second run with one click on «Jetzt synchronisieren» while it measures prints GREEN. The output line is quoted under `## Comments`.

## Comments

2026-12-09, integration branch at c20daa3be plus the `CODING_STANDARDS.md` rule, live Teams Org **Account**, one IMAP **MailSource**:

- `frame-budget.sh 3 3`: `GREEN: draw p95 11.3 ms (budget 16 ms), 0 stalls over 100 ms outside drawing`. Worst gap 21.3 ms (Settings, t=53.9 s). Before this spec: 625 ms at t=2.1 s (mail sync) and 271 ms at t=4.7 s (own Org **Presence** read).
- A first run under heavy build load (load average 21–29) showed 0 stalls too, but `draw p95 18.0 ms`: only 2040 frames, so Settings (draw p50 about 18 ms in every run) made up 11 % of them. Settings drawing is out of scope (spec).
- Run with one «Jetzt synchronisieren» click on a quiet machine (load below 2): `RED: draw p95 17.2 ms (budget 16 ms), 2 stalls over 100 ms outside drawing` (129 ms at 20.4 s, 126 ms at 65.4 s). Probes (`DEBUG-r11`, removed) put both in `apply_calendar_sync`: 124–132 ms per sync, the per-row SQLite writes of `apply_fetched_sync`. Mail, Presence, tray and token paths stayed under 20 ms. Draw p95 is the Settings share again; every other section was 2.5–8 ms. A run under another session's build (load 161–188) was not usable. Follow-up: ticket 06.
- After ticket 06, integration branch at 5ec1c7add, live Teams Org **Account**, one IMAP **MailSource**, one «Jetzt synchronisieren» click via the Command Palette while measuring (`frame-budget.sh 5 3`): `GREEN: draw p95 7.0 ms (budget 16 ms), 0 stalls over 100 ms outside drawing`. Worst gap 22.6 ms.
