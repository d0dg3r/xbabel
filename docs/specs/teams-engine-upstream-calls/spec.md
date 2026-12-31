# Feature Spec: Teams Engine Upstream Sync — Calls, Share and Session

**Status:** done (tickets 01–11; [12](issues/12-video-engine-hang-on-phoenix.md), a GPU hang found on 2026-12-29, waits for the owner's check in a real **Call**)

## Problem Statement

The in-tree Teams Engine (`vendor/teams-engine`) is a snapshot of the upstream library taken on 2026-12-03 (`IMPORT_SHA` `cbff89cc`). Since then upstream has fixed about sixty bugs in exactly the parts the **Hub** uses for Teams Org **Call**s and the Teams **Session**, and two security holes. None of them reach xbabel users today:

- A bot's adaptive card can make the page send the user's Teams token to the bot (GHSA-3mcx-xvjr-23qh), and an anonymous request can carry a body token.
- Screen share in direct **Call**s breaks when Teams refuses a share once, when someone is added while you share, after hold, or when the sharer changes.
- A **Call** drops instead of recovering after an ICE failure, a VPN switch or a network change, and outgoing camera bitrate does not recover after a hiccup.
- Joining a meeting can stay on «Joining» when the callback socket died; audio waits for the microphone before it connects.
- The camera menu on Linux lists unusable devices; camera backgrounds flicker or leave halos; video encode and decode run on the CPU where VA-API is available.
- An expiring **Session** stalls on «reconnecting» instead of asking to sign in, and several sign-in edge cases (passkey step, InteractionRequired, OS single sign-on, a personal Windows **Account**) block a work sign-in.

Cherry-picking one fix at a time by hand has not kept up, and the tree drifts further with every upstream week.

## Solution

Bring the upstream Teams Engine fixes for **Call**s, screen share, call media and the Teams **Session** since `cbff89cc` into `vendor/teams-engine` as cherry-picks, in themed waves, security first. Each wave keeps the upstream commit's own tests, adapts the **Hub**'s Teams and Jitsi **Provider** code to any engine API change, and stays green on the quality gate. A ledger next to the vendor tree records every upstream commit taken, adapted or skipped, so the next sync starts where this one ended. Fixes whose effect needs new **Hub** surface are taken into the engine and noted as follow-up work; this cut does not build new **Hub** UI.

## User Stories

1. As a Teams Org user, I want a bot's card never to receive my Teams token, so that a malicious or compromised bot cannot act as me.
2. As a Teams Org user, I want the engine to refuse an anonymous request that carries a token in its body, so that a crafted message cannot smuggle my token out.
3. As a maintainer, I want the two security fixes in their own first wave, so that they ship even if a later wave stalls.
4. As a **Call** participant, I want to share my screen in a direct **Call** with someone on Teams desktop without their camera stopping, so that we see each other while I present.
5. As a **Call** participant, I want to share again after Teams refused my first share, so that one refusal does not end sharing for the rest of the **Call**.
6. As a **Call** participant, I want only one of my shares to exist at a time and its settings retried when Teams rejects them, so that the other side sees one stable share.
7. As a **Call** participant, I want an idle presentation line in a direct **Call** to be reused, so that starting a share does not need a full renegotiation.
8. As a **Call** participant, I want to add someone to a direct **Call** while I share without the **Call** ending, so that escalating to a group works mid-presentation.
9. As a **Call** participant, I want a held **Call** to drop a pending screen frame when the sharer changes, so that I never see a stale frame of the previous sharer.
10. As a meeting participant, I want a meeting share that cannot resume sending to stop cleanly, so that others do not see a frozen picture.
11. As a group **Call** participant, I want an incoming group **Call** to show the shared screen and cameras, so that I see the same as in Teams.
12. As a direct **Call** participant, I want the other person's video to resume after hold, also when hold overlaps a remote offer, so that video does not stay black after a pause.
13. As a direct **Call** participant, I want the engine to stop requesting video when the other person stops sending on resume, so that the **Call** does not wait for video that never comes.
14. As a **Call** participant, I want an established **Call** to recover after an ICE failure, so that a short network loss does not hang up.
15. As a **Call** participant, I want a **Call** to recover when the network changes under it, as on a VPN switch, and meeting participants and media to be refreshed after it, so that I stay in the meeting.
16. As a **Call** participant, I want outgoing camera bitrate to recover after a network hiccup, so that my picture returns to full quality.
17. As a **Call** participant, I want the engine to pick the fastest Teams media relay, so that media does not always go through Europe.
18. As a **Call** participant, I want the encoder asked for key frames instead of a resolution nudge, so that a lost frame recovers without a quality drop.
19. As a meeting participant, I want joining to finish even when the callback socket died, so that I do not stay on «Joining».
20. As a meeting participant, I want call audio to connect without waiting for the microphone, and the microphone to open earlier when I join unmuted, so that my first words are heard.
21. As a meeting participant, I want a channel meeting to join the chat message it is anchored to, so that the meeting chat is the right **Conversation**.
22. As a presenter, I want to be asked to admit people waiting in the lobby, and a refused «Admit all» to say so once, so that the engine reports lobby state correctly.
23. As a meeting participant, I want the recording consent state known when I join a meeting that already requires it, so that the **Hub** can show it.
24. As a **Call** participant, I want hanging up to end the engine side at once, so that the **Call** surface closes without delay.
25. As a **Call** participant, I want a **Call** whose **Session** expired to ask for a new sign-in instead of blaming the connection, so that I know what to do.
26. As a **Call** participant, I want the call connection's drops and reconnects in the diagnostics log, so that a failed **Call** can be traced.
27. As a **Call** participant, I want call statistics (audio codec, bitrate, loss, dropouts) available from the engine, so that a call report can show them later.
28. As a **Call** participant, I want Teams to accept our audio RED and Opus to send FEC, so that my voice survives packet loss.
29. As a **Call** participant on Linux, I want the camera menu to show only usable cameras with whole names, so that I do not pick a metadata node.
30. As a **Call** participant, I want camera backgrounds covered from the first frame, without flicker where the picture holds still and with fewer halos, so that my room stays hidden.
31. As a **Call** participant on Linux, I want camera backgrounds composed on the GPU and segmentation accelerated on GPU or NPU where available, so that a **Call** costs less CPU.
32. As a **Call** participant on Linux, I want camera video encoded and incoming video decoded through VA-API where available, falling back to software when a driver is broken, without blocking the async runtime while probing, so that video is smooth and never fails because of the GPU.
33. As a **Call** participant, I want incoming I420 and NV12 frames converted without extra copies, so that the **Hub** spends less time per frame.
34. As a **Call** participant, I want a background picture saved with the wrong extension still applied, so that my chosen background works.
35. As a **Call** participant on GNOME, I want the screen not to dim or lock during a **Call**, so that I am not interrupted mid-meeting.
36. As a **Call** participant, I want turning noise suppression off to keep microphone gain and echo cancellation on, so that switching it off does not make me loud or echoing.
37. As a Teams Org user, I want an expiring **Session** to recover without stalling on «reconnecting», and to be asked to sign in when Teams can no longer renew it, so that the **Hub** does not hang silently.
38. As a Teams Org user, I want Teams web's InteractionRequired treated as a sign-in request, so that a conditional-access prompt reaches me.
39. As a Teams Org user, I want the sign-in to recover from a failed sign-in window and to reconnect at once after sign-in, so that I do not wait for a retry timer.
40. As a Teams Org user, I want the sign-in window to open for the Microsoft passkey step, so that passkey **Account**s can sign in.
41. As a Teams Org user, I want sign-in to retry without OS single sign-on before switching to a personal **Account**, and a personal Windows **Account** never to block a work sign-in, so that the right **Account** signs in.
42. As a Teams Org user, I want one held token lookup per scope, also for live updates, so that the **Session** does not ask the page for the same token repeatedly.
43. As a Teams Org user, I want presence to work in tenants that use the regional presence proxy and the presence endpoint registered like every other request, so that **Presence** is right in every tenant.
44. As a Teams Org user, I want buttons on cards from a bot installed for me to work, so that bot actions are not dead.
45. As a maintainer, I want every upstream commit in scope recorded in a ledger as taken, adapted or skipped with a reason, so that the next sync knows where to start.
46. As a maintainer, I want each upstream commit taken with its own tests, so that its behaviour stays locked down in our tree.
47. As a maintainer, I want the **Hub**'s Teams and Jitsi **Provider** code adapted in the same wave as an engine API change, so that every wave builds and passes the quality gate on its own.
48. As a maintainer, I want the banned upstream project name kept out of the tree when a commit carries it, so that the ADR-0021 guardrail stays green.
49. As a maintainer, I want new dependencies a wave brings recorded in the lock file and allowed by the release build, so that `--locked` builds keep working.
50. As a maintainer, I want fixes whose effect needs new **Hub** surface listed as follow-up work, so that engine sync and UI work do not block each other.

## Implementation Decisions

- **Source of truth for scope:** upstream library commits after `cbff89cc` up to upstream `main` at `112dac3a` (2026-12-18) that touch the vendored crates (`session`, `chatsvc`, `calling`, `webrtc-sys`, `libwebrtc`, `deep_filter`) and are about **Call**s, screen share, call media, the Teams **Session**, sign-in, **Presence** or the two card security fixes. 61 commits; the ledger lists them.
- **Cherry-pick, not re-snapshot:** the vendor tree carries our own changes (Personal **Call** signalling, Transcript tap, ScreenViewer modalities, ring and cancel fixes). A fresh snapshot would drop them, so each upstream commit is cherry-picked with paths moved under `vendor/teams-engine`, keeping the upstream subject and adding the upstream SHA as a trailer (`Upstream: <sha>`). `IMPORT_SHA` stays `cbff89cc`, as the vendor README asks.
- **Ledger:** a new file in the vendor tree lists every in-scope upstream commit with state `taken`, `adapted` (with what changed) or `skipped` (with why). It replaces nothing in `IMPORT_SHA` or NOTICE; the vendor README points to it.
- **Wave order and blocking edges:**
  1. Security: card token placeholder check (`f337c39a`), anonymous request with body token (`cc4b3e57`), bot-installed card buttons (`6b4678a0`). No dependency.
  2. Session and sign-in (`bf46995f`, `63e8b10c`, `97e1a70c`, `e736ee6c`, `2a2d1765`, `117bd5e9`, `4f3fab77`, `ab41b13a`, `6a1d0f7f`, `5520c23e`). After wave 1 (shared session request code).
  3. Mic chain API: noise suppression off keeps gain and echo cancellation (`8966371f`). Changes `MicSettings` and removes `NoiseSuppression`; the Teams and Jitsi **Provider**s and the **Hub**'s call device settings adapt in the same wave. Blocks every later calling wave.
  4. Screen share and hold in direct **Call**s (`31df024b`, `eef567d7`, `50d734f4`, `8435748a`, `aac08478`, `06c766d3`, `60906b50`, `650c0754`, `ee2d6e88`, `651cdfaf`, `08473cd8`). After wave 3 and after the ScreenViewer modalities fix (`fix/screen-share-modalities`) has landed on main, because both change the same signalling and SDP code.
  5. Call robustness and signalling (`f119fa30`, `4f3d4027`, `73a80c66`, `c8cc7489`, `ea9deb0b`, `0615e92f`, `c5f12565`, `77edd2ec`, `1aa5c65f`, `685af822`, `b5bfca1b`, `112dac3a`, `692e081a`, `7c4278df`, `fd828a3c`, `00a05690`, `f402c369`, `c729e88a`, `86407aa5`). After wave 4. `692e081a` adds a message id to the meeting target; the Teams **Provider** passes none until the **Hub** has one.
  6. Camera and video media (`b7ad265c`, `ed399f37`, `26849a7e`, `136d7b46`, `5605189c`, `5bd7df1e`, `5aa00f8f`, `34be020b`, `67e76e12`, `69e6530f`, `1a7715eb`, `9cbca026`, `c8d45759`, `1433dfaf`, `c6378470`, `d61e5885`, `59c06672`). After wave 3. Brings `wgpu`, `pollster` and `zbus` as engine dependencies; the OpenVINO device override from `69e6530f` is read from an `XBABEL_`-prefixed variable, not the upstream name.
- **Waves 4 and 6 touch different engine files** and can run in parallel once wave 3 is in; waves 1 and 2 share session code and run in order.
- **Adaptation rule:** when a cherry-pick conflicts with one of our local engine changes, our behaviour wins where it is covered by an xbabel test or a recorded live finding (for example ScreenViewer modalities, Personal signalling); otherwise upstream's. The ledger names every such merge.
- **Platform code:** commits that only change Windows or macOS code paths are taken as they are; they are not built on Linux. The ledger marks them `taken (not built here)`.
- **Not taken in this cut:** the headless voice-quality measurement tool (`066eb328`, dev tooling with a new FFT dependency); chat, calendar, search, emoji, personal-**Account** and channel commits; workspace-wide refactors and build-flag commits (`fb790414`, `dc8333b3`, `fbb5c721`). They are listed in the ledger as `skipped` with the reason «out of scope, own spec».

## Testing Decisions

- **Seam:** the **Provider** seam. A ticket is done when the upstream commit's own tests pass in our tree (crate-level tests in `calling`, `session`, `chatsvc`), the Teams and Jitsi **Provider** tests still pass, and `./scripts/quality-gate.sh` is green. No new **Hub**-seam test is required, because this cut adds no **Hub** behaviour.
- **Red first for adaptations:** where a cherry-pick needs our own adaptation (API change in the **Provider**, a merge with a local engine change), the adaptation gets a failing test before the fix, at the **Provider** seam (for example the Teams **Provider**'s mic settings mapping after `MicSettings` changes).
- **Security wave:** the card token tests from `f337c39a` (placeholder must occur exactly once, refused before any token is fetched) and the anonymous body token test from `cc4b3e57` must run and pass in our tree; a ticket that cannot carry them over is not done.
- **Our local behaviour stays locked:** the existing xbabel tests for ScreenViewer modalities, the screen line staying one line, Personal signalling, ring and cancel, and the Transcript tap must stay green after every wave.
- **Prior art:** crate-level tests already in `vendor/teams-engine/crates/calling` (signalling bodies, SDP golden files, hold state), Provider tests in `crates/xbabel-teams` for org call devices.
- **Live check:** after waves 4 and 5, the owner runs the live call test in `docs/agents/live-call-test.md` (direct **Call** with share in both orders, group **Call**, hold and resume, VPN switch). It is a ready-for-human ticket, not a gate for the other waves.

## Out of Scope

- New **Hub** surface for engine fixes that need one: presenter lobby admit prompt, recording consent prompt, call report with audio statistics, channel meeting chat anchoring in the **Hub**, the voice-quality measurement tool. They become a follow-up spec.
- Upstream chat, calendar, search, emoji, personal-**Account** and channel fixes in the vendored crates (about 40 commits): a separate sync spec.
- The upstream `browser` and `webview` crates: xbabel has its own Chromium pipe browser (`xbabel-core`). Ideas from upstream (Arch's `helium-browser` binary, Brave Origin, Flathub browsers) go to the Chromium browser list as their own work.
- A full re-snapshot and an `IMPORT_SHA` bump.
- An automatic mirror of upstream.

## Further Notes

- Upstream is the library named in ADR-0021; its remotes live in the sister checkout, not in this tree.
- A dry run on 2026-12-18 applied the in-scope and out-of-scope commits in order onto main: 73 of 103 applied without conflict; the workspace then failed to compile at about 25 sites, almost all from three engine API changes (`MicSettings` / `NoiseSuppression`, `MeetingTarget` message id, `chatsvc` signatures).
- The ScreenViewer modalities fix landed upstream as `#1226`. The owner closed this spec on 2026-12-20 without the live checklist in ticket 10.
- Follow-up **Hub** work (this cut takes the engine ability only):
  - Hold and resume: the engine has `CallCommand::Hold`; the **Hub** call dock and the Teams Org **Provider** do not expose it.
  - Presenter lobby prompt: `CallEvent::AdmitFailure` and `AdmitNotices` (a refused admit, including «Admit all», surfaces once as `ADMIT_FAILED_NOTICE` / `ADMIT_ALL_FAILED_NOTICE`). The engine already knows `MeetingRole::Presenter` on the roster.
  - Recording consent prompt: `Conversation.meeting_state` from the join answer, applied through `apply_conversation_update`, which sets `CallUpdate::ConsentRequired` when consent is already required at join.
  - Call report: `StatsSample.audio` (`AudioCounters`: codec, bytes, loss, concealed samples, FEC packets).
  - Channel meeting anchoring in the **Hub**: `MeetingTarget.message_id` (the chat message the meeting is anchored to). The Teams Org **Provider** still passes none until the **Hub** has one.
