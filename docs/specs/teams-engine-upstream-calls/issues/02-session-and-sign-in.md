# 02: Session and sign-in

**What to build:** An expiring Teams Org **Session** recovers without stalling on «reconnecting», and asks to sign in when Teams can no longer renew it or answers InteractionRequired. Sign-in recovers from a failed sign-in window, opens for the passkey step, retries without OS single sign-on before switching to a personal **Account**, and a personal Windows **Account** no longer blocks a work sign-in. One held token lookup per scope. **Presence** works in tenants with the regional presence proxy. See [spec](../spec.md).

**Blocked by:** 01

**Touches:** `vendor/teams-engine/crates/session/src/session.rs`, `vendor/teams-engine/crates/session/src/transport.rs`, `vendor/teams-engine/crates/session/src/native.rs`, `vendor/teams-engine/crates/session/src/app.rs`, `vendor/teams-engine/crates/session/src/error.rs`, `vendor/teams-engine/crates/session/src/lib.rs`, `vendor/teams-engine/crates/session/src/personal_account.rs`, `vendor/teams-engine/crates/session/assets/fetch.js`, `vendor/teams-engine/crates/chatsvc/src/presence.rs`, `vendor/teams-engine/crates/chatsvc/src/presence/`, `vendor/teams-engine/crates/chatsvc/assets/presence_base.js`, `vendor/teams-engine/crates/chatsvc/src/realtime/native.rs`, `crates/xbabel-teams/src/`

**Status:** done

**Upstream commits:**

- `bf46995f` fix(session): ask to sign in again when Teams can no longer renew the session (#355)
- `63e8b10c` fix(session): treat Teams web's InteractionRequired as a sign-in request (#655)
- `97e1a70c` fix(sign-in): the app recovers from a failed sign-in window and reconnects at once after sign-in (#369)
- `e736ee6c` perf(session): one held token lookup per scope, also for live updates (#661)
- `2a2d1765` fix(session): recover expired sessions without stalling on reconnecting (#832)
- `117bd5e9` fix(sign-in): retry without OS single sign-on before switching to personal (#374)
- `4f3fab77` fix(sign-in): open the sign-in window for the Microsoft passkey step (#949)
- `ab41b13a` fix(sign-in): a personal Windows account no longer blocks a work sign-in (#1057)
- `6a1d0f7f` fix(presence): presence works in tenants that use the regional presence proxy (#466)
- `5520c23e` fix(presence): register the presence endpoint as Web like every other request

- [x] Where an upstream change touches the **Session** paths our Teams **Provider** drives (window-less **Session**, CDP pipe), the Teams **Provider** tests for attach and recovery stay green; any adaptation gets a red test first at the Teams **Provider** seam.
- [x] Personal-**Account** paths that only exist upstream (their personal sign-in switch) are adapted to our Personal **Provider** or marked `skipped` with the reason.
- [x] Every upstream commit listed here is in the tree as one cherry-pick with paths under `vendor/teams-engine`, the upstream subject kept and an `Upstream: <sha>` trailer; its own tests run and pass in our tree (**Provider** seam: the `calling` / `session` / `chatsvc` crate tests).
- [x] Each listed commit's ledger row says `taken`, `adapted` (what changed) or `skipped` (why).
- [x] Our local engine behaviour stays green: ScreenViewer modalities, screen line stays one line, Personal signalling, ring and cancel, Transcript tap.
- [x] `./scripts/quality-gate.sh` and `./scripts/check-agent-guardrails.sh` green.

## Comments

- All ten upstream commits are in, each its own commit with upstream subject and author and an `Upstream:` trailer. Taken: `97e1a70c`, `e736ee6c`, `117bd5e9` (example only), `4f3fab77`, `ab41b13a`, `5520c23e`. Adapted: `bf46995f`, `63e8b10c`, `2a2d1765`, `6a1d0f7f`. Ledger rows say what changed.
- Red first: each commit's own tests failed against our tree before its change (compile or run). The `fetch.js` sign-in check has new node tests in `crates/session/tests/fetch_js.rs`.
- Our `fetch.js` still offers refresh tokens past their cached expiry (`refresh_past_expiry`), so the sign-in request comes from Teams web's auth state (LoginError, InteractionRequired), not from all refresh tokens looking expired. Two local commits follow: the check now runs after the refresh tokens were tried, so Microsoft's own refusal (AADSTS700084) keeps its reason. And the **Hub** opens the sign-in window for "Teams web asks to sign in again" and keeps it up like an expired SPA refresh token (red test at the **Hub** session seam). Before that it would have ignored this `interaction_required`.
- OS single sign-on pieces (`117bd5e9`, `ab41b13a`): the engine parts are in. Our Chromium pipe **Session** has no OS single sign-on, so the transport keeps `os_sso_took_personal_account() == false`, and there is no OS single sign-on retry before the personal **Account** switch. No DevTools port.
- Follow-up: our Teams Org **Provider** builds `PresenceService::with_transport` and its own pubsub URL, so it still uses the default presence host. Only `PresenceService::new` and `PresenceLookup` find the regional proxy. A Trouter that stops on a refused token comes back when the **Hub** starts the **Session** again.
