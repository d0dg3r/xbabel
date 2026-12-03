# Teams Personal 1:1 Calling Capture — Attachability to Native CallEngine

**Date:** 2026-12-03

**Question:** Can Teams Personal (`teams.live.com`) 1:1 calling be captured and plugged into the same native `calling` `CallEngine` / Hub **Call** path that Org already uses — and what concrete signaling, Trouter, ICE/TURN, cookies/headers, and Hub seams are required or missing today?

---

## Executive answer

**Unknown-with-gaps (intended feasible, blocked until capture).** Product ADRs (0018 / 0019) and Wave‑1 specs already decide that Wave 2 must attach Personal 1:1 **Call**s to the same native `calling` media pipeline and Hub **Call** surface — not MeetingStage Plan‑B. That intent is clear. **Evidence that Org’s signaling stack works unchanged on Personal does not exist in-tree:** `PersonalOperation::CallSignalling` and `RealtimeConnect` are `NotResearched`; `CallingSpikeItem::ALL` (8 items) is still a red gate; the referenced capture notebook `docs/research/internal-endpoints.md` is **absent**. Org `CallEngine` is wired to work-only IC3/Graph/`teams.microsoft.com` flightproxy/`8:orgid:` MRI/`trap/tokens` TURN and a ringable Trouter realtime that acquires tokens via `App::Teams` + IC3 — a path Personal MSA accounts permanently refuse (`AADSTS9002332`). Hub wiring today fail-opens Personal calling (`TeamsPersonalLibraryCall` + Wave‑2 UI gate) and never starts `CallEngine` for Personal (no `poll_session`, no call starter branch). **Media (WebRTC audio/video) is the reusable part; attachability hinges on capturing Personal signaling + calling Trouter + TURN/auth and adapting the Org seams — not on inventing a second Hub Call UI.**

---

## Org reference path (what already works)

### Dual realtime ownership (calling vs chat)

Org keeps **two** independent `chatsvc::Realtime` instances with distinct `InstanceNames` so calling and chat do not share one page-global Trouter client (ADR-0019):

| Role | Config | Ringable / callbacks | Owner |
| --- | --- | --- | --- |
| **Call signaling realtime** | `calling::calling_realtime_config` → globals `__callingTrouter` / `__callingRealtime` | `ringable: true`, `forward_callbacks: true` | `CallEngine::start` |
| **Chat realtime** | `xbabel_teams::org_realtime::org_chat_realtime_config` → `__xbabelChatTrouter` / `__xbabelChatRealtime` | `ringable: false`, `forward_callbacks: false` | Hub `TokioLiveTeamsBridge` via `run_org_chat_realtime` |

Sources: `vendor/teams-engine/crates/calling/src/engine.rs` (≈39–54, 274–356), `crates/xbabel-teams/src/org_realtime.rs` (≈12–28), `crates/xbabel-app/src/controller/session_lifecycle.rs` (≈213–227, 373–422).

### CallEngine start sequence (Org)

1. Open two CDP `session::Session` handles (`session` + `poll_session`) via `TeamsLibrarySession::connect_org_with_transports` / `SessionConfig::for_app()` (`crates/xbabel-teams/src/library_sessions.rs` ≈20–34).
2. `CallEngine::start(session, poll_session, EngineConfig::default())`:
   - Starts ringable `Realtime` and waits ≤30s for `RealtimeEvent::Endpoint` (Trouter endpoint id + `trouterUri`).
   - `fetch_self` → Graph `GET {GRAPH}/v1.0/me?$select=id,displayName` with `User.ReadBasic.All` → `SelfIdentity { object_id, display_name }`.
   - Prefetches TURN via `RelayCache::grant` → `GET https://teams.microsoft.com/trap/tokens` under **IC3** scope `Teams.AccessAsUser.All`.
   - Spawns `pump_realtime`, `route_callbacks`, relay prefetch task.
3. Local participant MRI is hard-coded as `8:orgid:{object_id}` (`engine.rs` ≈188–195; call setup ≈123).
4. Callback URLs are built from the Trouter URI with `unifiedPresenceService` suffix stripped (`callback_base`, `engine.rs` ≈56–62, 198–202).

### Signaling & media negotiation (Org)

- Outbound 1:1: `Signaling::create_conversation` → `POST https://api-emea.flightproxy.teams.microsoft.com/api/v2/epconv` with `epconv_body` (SDP as `application/sdp-ngc-1.0`, Skype chain/message client headers, `MS-Teams-Region/Partition/Ring`, routed through flightproxy for `*.skype.com` backends).
- Auth for signaling exchanges: `session.batch(..., &ic3_scope())` — **work IC3**, not page SkypeToken (`signaling.rs` ≈322–343; `relay::ic3_scope`).
- Trusted bearer hosts for call links: `teams.microsoft.com` domain rule (`TEAMS_HOSTS` in `signaling.rs` ≈30).
- 1:1 thread id derivation assumes Org MRIs: `one_to_one_thread` strips only `8:orgid:` (`signaling.rs` ≈1105–1114).
- Incoming rings: Trouter push decoded in `push::decode_push` → `EngineEvent::Incoming`; accept/decline via ring commands.

### Hub seam (Org)

- Live bridge `call_starter` runs **only** when `kind == TeamsAccountKind::Org` (`session_lifecycle.rs` ≈335–423).
- On `LiveTeamsEvent::CallEngineAttached`, Hub attaches `TeamsOrgLiveCallProvider` (`org_call::start_live_org_call_bridge` → `spawn_org_call_bridge`) mapping `CallCommand`/`CallEvent` ↔ `CallEngine` (`org_call.rs` ≈842–1004; `session_lifecycle.rs` ≈683–696).
- Directory → dial uses Org `CallProvider` / live bridge; Personal is gated separately (below).

---

## Personal today (what works, what gates)

### Working Wave‑1 Personal surfaces

Researched `PersonalOperation`s only (`protocol.rs` ≈48–54):

- `ListConversations`, `ReadMessages`, `SendMessage`, `SearchPeople`

Transport: `PersonalCookieTransport` — page script on `App::Personal` / `teams.live.com`, attaches in-page MSAL bearer + `X-Skypetoken`; Rust never holds consumer tokens (`cookie_fetch.rs` ≈1–52; `TokenPlane::personal()` → `TokenTransport::PageFetch`, `token_plane.rs` ≈11–36; `SessionConfig::for_personal()`, `session.rs` ≈73–79).

Proven hosts (`hosts.rs`): CSA updates, consumer chatsvc conversations, MT people search — all under `https://teams.live.com/...`. Chat fixture MRI example uses `8:live:…` contact paths (`chat.rs` ≈177).

Hub: Personal library chat attaches live; Presence and Call attach as **fail-open gates** (`chats.rs` ≈344–365; `session_lifecycle` tests ≈1132–1158).

### Explicit calling / realtime gates

| Gate | Behaviour | Source |
| --- | --- | --- |
| `PersonalOperation::CallSignalling` | `is_researched() == false` → `NotResearched` | `protocol.rs` ≈23–54, 120–128 |
| `PersonalOperation::RealtimeConnect` | same | `protocol.rs`; `ChatParityStage::Realtime` |
| `ensure_product_calling` | always errs until CallSignalling researched | `personal/calling.rs` ≈45–48 |
| `CallingSpikeItem::ALL` (8) | checklist only; product must stay blocked | `calling.rs` ≈7–42, tests ≈59–64 |
| `TeamsPersonalLibraryCall` | every `CallProvider` method → `CallSignalling` NotResearched | `personal_chat.rs` ≈827–878 |
| `start_personal_realtime()` | NotResearched `RealtimeConnect` | `personal_chat.rs` ≈495–498 |
| Hub Wave‑2 UI | `directory_person_call_actions` → `can_dial: false`, `wave2_unavailable: true`; `call_directory_person` returns Wave‑2 message | `chats.rs` ≈1745–1797; `catalog.rs` ≈314–322 |
| Conversation header dial | **Org-only** (`is_org` check); Personal 1:1 header has no dial actions | `chats.rs` ≈1802–1818 |
| Live CallEngine | starter branch skipped for Personal; Personal has `poll_session: None` | `session_lifecycle.rs` ≈335+; `library_sessions.rs` ≈37–47, 67–72 |

### CallingSpike checklist state

All items are **definition-only**; none have capture/implementation proof in this tree (`personal/calling.rs`):

1. `outbound_inbound`
2. `signalling`
3. `ice_turn`
4. `audio`
5. `video`
6. `hang_up`
7. `reconnect`
8. `token_renewal_during_call`

Comment at file head: WebRTC media may be reused; **signalling and TURN must be proven with two consenting personal accounts** before product code (references engine «ADR 0027»; that ADR is **not** present under xbabel `docs/adr/` — only cited inside `vendor/teams-engine` comments).

### Docs / capture notebook gaps

- **`docs/research/internal-endpoints.md`:** referenced by `chatsvc/src/personal/mod.rs` as the sanitised `teams.live.com` capture home — **file does not exist** (confirmed 2026-12-03).
- **ADR-0021** exists as `docs/adr/0021-in-tree-teams-engine.md` (in-tree ownership; explicitly says Personal Wave‑2 capture is **not** part of that cut).
- Prior research note `docs/research/teams-live-1to1-calling-and-chat.md` correctly flags Personal calling/realtime as NotResearched; parts of its Hub wiring status are **stale** relative to landed Wave‑1 Org live CallEngine + Org chat realtime (prefer this note + current sources for Personal attachability).

---

## Capture gaps (vs Org)

### 1. Signaling

**Org today:** IC3-batched `POST …/flightproxy…/epconv` (+ follow-on attach/progress/acceptance/leave links), Skype client headers, EMEA flightproxy constants, `8:orgid:` participants, Graph identity.

**Personal missing:**

- No researched Personal call-create / answer / hang-up / renegotiation hosts, methods, or JSON shapes (`CallSignalling` NotResearched).
- No evidence whether Personal still uses epconv/flightproxy on `teams.microsoft.com` / `*.skype.com`, a `teams.live.com` consumer proxy, or a different NGC path.
- Org `ensure_teams_url` / `TEAMS_HOSTS` only allow `teams.microsoft.com`; Personal origin is `teams.live.com` — bearer link trust rules for Personal call links are undefined.
- `one_to_one_thread` and `Inner::participant` assume `8:orgid:`; Personal contacts may be `8:live:…` (chat fixture). MRI prefix + thread composition for Personal dial must be captured before reusing Org invite helpers.
- `fetch_self` uses Graph `/me` with a work Graph scope — not proven for Personal page-fetch Sessions (Personal Wave‑1 identity comes from chatsvc/CSA/people, not this Graph call).

**Do not invent endpoints.** Capture must document host, method, required cookies/headers, request/response shape, and whether requests stay page-fetch-only.

### 2. Trouter / realtime for calling

**Org today:** Native (default) or page Trouter against `*.trouter.teams.microsoft.com`; host discovery via `App::Teams` + spaces authz script; native token via `App::Teams` + IC3 (`realtime/host.rs`, `realtime/native.rs` ≈376–391). CallEngine needs `forward_callbacks` + `ringable` for push rings and callAgent callbacks.

**Personal missing:**

- `RealtimeConnect` NotResearched — no Personal Trouter host, registration, or callback path documented.
- Work IC3 / `App::Teams` token acquisition is **wrong** for Personal MSA (`AADSTS9002332` / `is_consumer_token_refused`, `personal_account.rs`; ADR-0018).
- Personal Session only parks `App::Personal` tabs (`SessionConfig::for_personal`); CallEngine’s default realtime stack expects work Teams tab + IC3.
- Even if Personal Trouter exists under the same `*.trouter.teams.microsoft.com` domain, **auth material and registration body** must be captured under page-fetch / consumer tokens — Org native IC3 cannot be assumed.
- Hub already decided chat Presence/typing are **out of Wave‑2 Call DoD** (grill); calling still needs **calling** realtime (ringable + callbacks), which is a separate instance concern like Org’s dual `InstanceNames`.

### 3. ICE / TURN

**Org today:** `GET https://teams.microsoft.com/trap/tokens` (api-version 2, `X-MS-Migration`) → username/password → `turn:` / `turns:` against `gateway-eu.az.relay.teams.cloud.microsoft` (`relay.rs` ≈10–79). Prefetch at engine start and again on ring.

**Personal missing:**

- No Personal relay grant URL, headers, or host in researched hosts.
- Org grant rides IC3 native HTTP; Personal forbids native consumer tokens in Rust (`TokenPlane::personal`). If Personal uses the same trap/tokens host, capture must show how the **page** obtains it (SkypeToken / MSAL audience) without copying HAR secrets into product (`rejects_har_credential_replay`, `calling.rs` ≈50–53).
- Spike item `IceTurn` + `TokenRenewalDuringCall` explicitly mark mid-call credential refresh as required proof.

### 4. Auth / cookies / headers

| Concern | Org | Personal today |
| --- | --- | --- |
| Transport | Native HTTP + browser MSAL unseal (`TokenPlane::work`) | Page-fetch only; SkypeToken + MSAL stay in page |
| Calling scopes | IC3 `Teams.AccessAsUser.All`, Spaces `authorization.readwrite`, Graph `User.ReadBasic.All` | Work IC3 refused for MSA; consumer path undocumented for calling |
| Chat headers | IC3 / Skype as coded in chatsvc | Page script adds SkypeToken for chatsvc/CSA/people |
| Signaling headers | `X-Microsoft-Skype-*`, `MS-Teams-Region/Partition/Ring`, `X-MS-Migration` | Unknown for Personal calls |
| Credential hygiene | Tokens not on plain disk (ADR-0004) | Same; plus HAR replay ban for calling spike |

### 5. Hub wiring differences vs Org

| Seam | Org | Personal today | Wave‑2 need |
| --- | --- | --- | --- |
| Library Session | `session` + `poll_session` | single page-fetch Session | Likely second CDP handle (or proven non-blocking alternative) for broker long-poll |
| CallEngine start | `call_starter` on Org connect | never started | Personal starter after capture; fail-open until green spike |
| CallProvider | `TeamsOrgLiveCallProvider` | stub `TeamsPersonalLibraryCall` | Bridge analogous to Org (reuse `spawn_org_call_bridge` pattern / shared port) |
| Directory dial | live | Wave‑2 unavailable string | Remove gate when CallSignalling + spike green |
| 1:1 header dial | Org only | none | Same Hub Call actions as Org |
| Chat realtime | dedicated Org Realtime | gated NotResearched | **Not required** for Call-first Wave‑2 DoD per grill |
| Scheduled Personal meeting | MeetingStage | stays MeetingStage | unchanged until later; not 1:1 Plan‑B |

Product intent for the attach shape is already written: ADR-0018 Wave 2 «signaling, Trouter, and TURN capture… same native `calling` media pipeline»; ADR-0019 «Wave 2 houses the Personal signaling and realtime adapter inside `xbabel-teams` (reusing `calling`'s WebRTC…) once the two-account capture spike completes.»

---

Prototype harness (not yet run): `spikes/teams-personal-calling-capture/`. Verdict stays empty until a two-account capture fills it.

## Concrete next de-risk steps (`/prototype`)

Smallest experiment that **proves or kills** attachability — disposable spike under `spikes/`, two consenting Personal accounts, **no** Hub product wiring, **no** HAR credential commit:

1. **Capture-only session (kill criteria first).** With both accounts signed into `teams.live.com` in isolated Chromium profiles, place/answer a browser 1:1 call and record **sanitised** (hosts, methods, header *names*, JSON shapes — strip tokens/cookies) for:
   - call create / ring / accept / hang-up
   - Trouter (or other) realtime registration + incoming ring push + callAgent callbacks
   - ICE/TURN credential fetch + relay hosts
   - identity / MRI form (`8:live:` vs `8:orgid:` vs other) and 1:1 thread id
   - token renewal behaviour mid-call  
   Write results into a new sanitised notebook (restore the missing `docs/research/internal-endpoints.md` role, or an adjacent spike README). If Personal calling cannot be observed as NGC-like WebRTC with obtainable relay + signaling URLs → **kill** native CallEngine attach; revisit only with new evidence.

2. **Auth path probe.** From a Personal `SessionConfig::for_personal()` handle, attempt (read-only / expected-fail logged): Org-style IC3 `trap/tokens`, Graph `/me`, and Trouter native token. Expect IC3 refusal (`AADSTS9002332`). Then probe **page-fetch** equivalents discovered in step 1. Kill if no non-IC3 way exists to obtain signaling + TURN credentials without persisting secrets.

3. **Minimal CallEngine attach probe (only if step 1 shows Org-similar NGC + Trouter + TURN).** Throwaway binary that:
   - builds Personal Sessions (likely `session` + `poll_session` CDP pair on the Personal partition)
   - supplies captured Personal signaling/TURN/Trouter adapters (spike forks or shims — not product)
   - places outbound audio 1:1 and answers inbound once  
   Success = media path reuses `calling` PeerConnection + Hub-shaped events. Failure modes that kill «drop-in Org CallEngine»: incompatible MRI/thread model, non-Trouter signaling that cannot feed `route_callbacks`, or TURN that cannot feed `RelayGrant::ice_server`.

4. **Do not** remove Hub Wave‑2 gates, implement `TeamsPersonalLibraryCall`, or mark `CallSignalling` researched until spike checklist items are green and credentials stay out of git.

---

## Explicit out-of-scope (matching the agreed grill)

- Screen **share** is not a Wave‑2 DoD blocker (audio+video 1:1 in+out is).
- Personal **chat** stays page-fetch; no Presence/typing realtime bundle required for Call-first.
- Scheduled Personal meetings stay **MeetingStage**; no group Call; **no MeetingStage-1:1 Plan‑B**.
- Same Hub **Call** surface as Org after attach; keep fail-open NotResearched / Wave‑2 gate until live.
- Vertical work later spans vendor/teams-engine capture + Personal CallProvider/Bridge + Hub gate removal; feature slug later: `teams-personal-1to1-calling` — **this file is research only** (no spec/tickets/product code).

---

## Sources

### ADRs / specs

- `docs/adr/0018-teams-provider-from-rusty-teams.md` — dual Account Provider; Wave 2 Personal signaling/Trouter/TURN → native `calling`; IC3 refuses Personal MSA; scheduled Personal meeting MeetingStage until capture
- `docs/adr/0019-live-teams-calling-runtime-and-media-seam.md` — Wave 1/2 parity; reject MeetingStage for Personal 1:1; dual Realtime `InstanceNames`; Wave 2 adapter in `xbabel-teams`
- `docs/adr/0021-in-tree-teams-engine.md` — in-tree `vendor/teams-engine`; Wave‑2 capture out of that cut
- `docs/adr/0003-hybrid-calling-and-meeting-stage.md` — MeetingStage for non-native platforms / Personal fallback history
- `docs/adr/0006-teams-session-for-chat-and-org-calls.md` — historical Session-borrow model (superseded for Org native Call by 0018/0019 live path)
- `docs/specs/teams-live-1to1-calling/spec.md` — Wave 1 Org live Call + Personal chat; Personal calling Wave 2
- `docs/specs/teams-library-provider/spec.md` — Personal gate; researched ops only
- `docs/specs/teams-library-provider/issues/04-personal-list-and-gate.md` — Personal Call fails open

### Engine (vendor/teams-engine)

- `crates/chatsvc/src/personal/mod.rs` — references missing `docs/research/internal-endpoints.md`
- `crates/chatsvc/src/personal/protocol.rs` — researched ops; `CallSignalling` / `RealtimeConnect` NotResearched
- `crates/chatsvc/src/personal/calling.rs` — CallingSpike checklist + product calling block
- `crates/chatsvc/src/personal/hosts.rs`, `cookie_fetch.rs`, `chat.rs`, `people.rs` — Personal hosts, page-fetch auth, `8:live:` fixture
- `crates/chatsvc/src/realtime/mod.rs`, `host.rs`, `native.rs` — Trouter default host, IC3/App::Teams token + discover
- `crates/calling/src/engine.rs` — CallEngine start, calling realtime config, `8:orgid:` participant, dual Session
- `crates/calling/src/signaling.rs` — epconv, IC3 batch, flightproxy, Graph `fetch_self`, `one_to_one_thread`
- `crates/calling/src/relay.rs` — `trap/tokens`, ICE server URLs
- `crates/session/src/token_plane.rs`, `session.rs` (`for_personal`), `app.rs`, `personal_account.rs`, `trusted_url.rs`

### Hub / Provider crates

- `crates/xbabel-teams/src/org_call.rs` — live Org CallEngine bridge
- `crates/xbabel-teams/src/org_realtime.rs` — separate Org chat Realtime
- `crates/xbabel-teams/src/personal_chat.rs` — Personal Call/Presence/realtime gates
- `crates/xbabel-teams/src/library_sessions.rs` — Org dual Session vs Personal single page-fetch
- `crates/xbabel-app/src/controller/session_lifecycle.rs` — Org-only CallEngine attach
- `crates/xbabel-app/src/controller/chats.rs` — Wave‑2 directory dial gate; Personal CallProvider attach
- `crates/xbabel-app/src/controller/catalog.rs` — Wave‑2 user-facing copy

### Absent / cited elsewhere

- **Missing:** `docs/research/internal-endpoints.md` (cited by personal `mod.rs`, not in repo)
- **Cited in engine comments only:** «ADR 0027» (Personal page-fetch / Teams Free) — no matching file under xbabel `docs/adr/`
- Prior note (partially stale on Hub wiring): `docs/research/teams-live-1to1-calling-and-chat.md`
