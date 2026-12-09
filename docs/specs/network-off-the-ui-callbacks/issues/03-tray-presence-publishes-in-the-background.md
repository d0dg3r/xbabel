# 03: A tray Presence choice publishes in the background

**What to build:** A tray **Presence** choice shows at once and starts one background publish per publishing **Account**. When all publishes of that choice have answered, today's rule applies: at least one accepted keeps the choice; all rejected clear it and show the existing notice. Each choice carries a sequence number; answers of an older choice are dropped.

**Blocked by:** 02

**Touches:** `crates/xbabel-teams/src/org_presence.rs`, `crates/xbabel-app/src/controller/chats/hub_tray.rs`, `crates/xbabel-app/src/hub_tick.rs`, `crates/xbabel-app/src/controller/chats/tests/`

**Status:** ready-for-agent

- [ ] **Hub**: with a fake `CardTransport` that holds the publish, a tray choice returns without waiting and the tray shows the choice at once.
- [ ] **Hub**: when every publishing **Account** rejects, the choice clears and the existing notice shows after the answers land.
- [ ] **Hub**: when one **Account** accepts and one rejects, the choice stays and the notice names the rejecting **Account**.
- [ ] **Hub**: two choices in a row; the late answer of the first changes neither the choice nor the notice.
- [ ] `publish_presence_choice` no longer calls `accept_presence_choice` synchronously.
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.
