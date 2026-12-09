# 01: The seven review findings are cleaned up

**What to build:** The seven judgement calls from the Standards review of `network-off-the-ui-callbacks`, as listed under Implementation Decisions in the spec. Behaviour stays the same.

**Blocked by:** none

**Touches:** `crates/xbabel-app/src/ui_settings/mod.rs`, `crates/xbabel-app/src/controller/hub_sync.rs`, `crates/xbabel-app/src/controller/outlook_token_renewal.rs`, `crates/xbabel-mail/src/sync.rs`, `crates/xbabel-app/src/controller/chats/hub_tray.rs`, `crates/xbabel-teams/src/org_presence.rs`, `crates/xbabel-core/src/contracts.rs`

**Status:** ready-for-agent

- [ ] One helper starts the background calendar fetch for both `trigger_sync` and `start_calendar_refetch`.
- [ ] `apply_mail_sync` uses a live source id set exported by `xbabel-mail` instead of building its own.
- [ ] `PresenceChoiceRound` owns starting a round, noting an answer and telling whether it settled; `hub_tray.rs` no longer edits its fields one by one.
- [ ] A `FetchedCalendar` value replaces the loose `(events, synced, errors)` arguments of `apply_calendar_sync` and `apply_calendar_refetch`.
- [ ] A **Presence** request whose answer is known at once (no publisher, InCall) is ready without starting a background job.
- [ ] `take_own_presence` on the **Presence** contract has a doc comment saying why an Org-only read sits on the shared contract.
- [ ] The «Teams-Presence-Anfrage abgebrochen» error literal follows its module's convention.
- [ ] Existing tests pass with unchanged assertions; `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.
