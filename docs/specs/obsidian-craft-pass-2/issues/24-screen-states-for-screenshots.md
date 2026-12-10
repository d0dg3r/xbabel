# 24: Named screen states for the screenshot run

**What to build:** Ticket 14's screenshot run cannot reach most states with the keyboard, and mouse automation does not work on the desktop. The states it misses are:
- the calendar Day, Month and Agenda views
- the new-chat card
- the **Personen** form and hint
- the **Drafts** preview
- every **Settings** area besides **Account**s

The fix: at startup, the app reads an optional environment variable `XBABEL_SCREEN=<name>` once and puts the **Hub** into the named state through the same `HubController` methods a click uses. The state is not persisted: `launch_section` and every other config value stay untouched, and the next start without the variable is a normal start. An unknown name is ignored and logged once. Each state the ticket 14 list needs has a name, for example `calendar-day`, `calendar-month`, `calendar-agenda`, `new-chat`, `personen-form`, `personen-hint`, `drafts-preview` and `settings-<area>`. The screenshot profile's `run.sh` passes the variable through.

**Blocked by:** None

**Status:** ready-for-agent

**Touches:** a new controller module (e.g. `crates/xbabel-app/src/controller/screen_state.rs`), `crates/xbabel-app/src/main.rs` (one call at startup; must not grow past its ceiling, so move code out if needed)

- [ ] **Hub** (screen states): `HubController` applies each named state, and a test per state checks the resulting section and sub-state. Applying a state writes nothing to the config.
- [ ] **Hub** (unknown name): an unknown name leaves the **Hub** at its normal launch section.
- [ ] `main.rs` reads `XBABEL_SCREEN` once at startup and hands it to the Hub (shell test).
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.

## Comments
