# 01: Org Provider publishes a Presence choice

**What to build:** `OrgPresencePublisher` in `crates/xbabel-teams/src/org_presence.rs` runs `chatsvc::PresenceService::set_availability` and `status` on a Tokio runtime handle over a `CardTransport` it builds per request (`SessionCardTransport` for a live **Session**, a fake in tests). `TeamsOrgLibraryPresence::with_publisher` stores it. With a publisher and a connected **Session**, the **Provider** accepts Available, Busy, Away, and Offline, maps each to the Teams forced availability of the same name without expiry, and reports the choice as its own **Presence** after a 2xx answer. A non-2xx answer, a transport error, or a 5 second timeout rejects the choice and keeps the previous value. InCall is rejected as unsupported. `refresh_own_presence` reads the **Account**'s own **Presence** through the same publisher.

**Blocked by:** none

**Status:** done

**Touches:** `crates/xbabel-teams/src/org_presence.rs`, `crates/xbabel-teams/src/org_chat/mod.rs`, `crates/xbabel-teams/src/org_chat/org_list_flags.rs`, `crates/xbabel-teams/tests/org_presence_publish.rs`

- [x] **Provider** (`xbabel-teams`): `TeamsOrgLibraryPresence` without a publisher does not accept a choice; with one it does while connected and not after `mark_session_down`.
- [x] **Provider** (`xbabel-teams`): `accept_presence_choice(Busy)` sends exactly one `PUT https://presence.teams.microsoft.com/v1/me/forceavailability/` with body `{"availability":"Busy"}` on the presence scope, and `current_presence` is then Busy. Available and Away map to the codes of the same name; Offline sends `Offline` with activity `OffWork`, as Teams does for appear offline.
- [x] **Provider** (`xbabel-teams`): an HTTP 500 answer rejects the choice and leaves `current_presence` unchanged; InCall is rejected without a request.
- [x] **Provider** (`xbabel-teams`): `refresh_own_presence` posts `getpresence` for the signed-in MRI and stores the mapped **Presence**.
- [x] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.
