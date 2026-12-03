# Feature Spec: Live Teams 1:1 Calling, In-Call Companion & People Search (Wave 1)

**Status:** ready-for-agent

## Problem Statement

**Hub** users already have Teams **Provider** contracts and headless tests, but live Teams **Session**s stay offline once Chromium starts, Org **Call**s have no connected transport or video/screen-share rendering, sending messages in a **Conversation** while in an active **Call** is rejected, and users cannot search a **DirectoryPerson** live and jump directly into a Teams-grade 1:1 **Call** with live chat, **Person**-linked **MailMessage**s, and **UnifiedEvent** scheduling side by side.

## Solution

Wire live `session`, `chatsvc`, and `calling` from the in-tree Teams Engine (`vendor/teams-engine`, ADR-0019) into **xbabel** on a parity architecture shared by Org and Personal **Account**s. **Wave 1** brings live Org 1:1 (and compatible group and scheduled meeting) **Call**s, Teams-grade audio (DeepFilterNet3 noise suppression, device pickers, health telemetry), HD camera and remote video rendering in GPUI, Linux Wayland/PipeWire and X11 screen sharing, live **DirectoryPerson** search → 1:1 **Conversation** or direct Audio/Video **Call**, live realtime chat, and the modular collapsible/repositionable 3-slot In-Call Widget Cockpit (`Chat`, `Mails`, `Kalender`) inside the single **Hub** window — while bringing Personal (`teams.live.com`) live search, **Conversation** list, history, and send online on the same parity UI and holding Personal calling/realtime for Wave 2 once captured.

## User Stories

### Live Session & Multi-Account Parity

1. As a user, I want my Org **Account** and Personal **Account** to connect their live browser **Session**s automatically once Chromium is ready, so that chat, directory search, and calling become usable without manual restart.
2. As a user, I want my Teams **Session** sign-in state to persist inside the browser profile across **Hub** restarts without writing plaintext credentials or cookies to disk, so that I do not have to re-authenticate on every launch.
3. As a user, I want Org and Personal **Account**s to run concurrently and respect the **Context** filter (`All`, `Work`, `Personal`), so that one **Account** never restarts or blocks the other.
4. As a user, I want failed **Session**, chat, directory, or calling operations to surface clear errors inside the **Hub** without wiping cached lists or falling back to page-bridge scraping, so that failures stay transparent.

### DirectoryPerson Search → 1:1 Conversation & 1:1 Call

5. As a user, I want a compact **DirectoryPerson** search input in the Call toolbar (and in Chats) that opens a floating results dropdown as I focus or type, so that search takes no permanent column width when idle.
6. As a user, I want **DirectoryPerson** search to query live Org and Personal directories filtered by the active **Context**, so that I can find colleagues on my work tenant and people on my personal account from the same place.
7. As a user, I want clicking a **DirectoryPerson** row (or its **Chat** action) to resolve or create the live 1:1 **Conversation** with that **Participant** and open it, so that the **Conversation** uses the real Teams thread identifier rather than an offline placeholder.
8. As a user, I want direct **Anrufen** (Audio, camera off) and **Video** (camera on) actions on each **DirectoryPerson** hit and in a 1:1 **Conversation** header, so that I can place a 1:1 **Call** in one click with the **Conversation** already resolved for in-call chat.
9. As a user, I want a **DirectoryPerson** whose email matches an existing **Person** to stay a **DirectoryPerson** in search while linking to that **Person** for **MailMessage**s and **UnifiedEvent**s, so that search never pollutes my **AddressBookSource**s.
10. As a user, I want Personal **DirectoryPerson** hits to show the same parity action layout while clearly reporting that Personal calling lands in Wave 2 when clicked, so that the interface stays consistent without pretending to dial an uncaptured route.

### 1:1 Call Lifecycle (Outgoing, Incoming & Multi-Call Rules)

11. As a user, I want placing an outgoing 1:1 Org **Call** to show dialing and ringing progress before transitioning to connected state, so that I know the remote side is being rung.
12. As a user, I want incoming Org **Call**s to appear as a prominent banner in the **Hub** with caller identity, audio/video indicator, **Annehmen (Audio)**, **Annehmen (Video)**, and **Ablehnen**, so that I can choose how to answer.
13. As a user, I want incoming **Call** banners to remain visible during **Context** quiet hours while suppressing only the ring sound and desktop notification, so that I do not miss urgent calls silently.
14. As a user, I want only one active **Call** per **Account**, where accepting an incoming **Call** on a busy **Account** ends the active **Call** first and rejecting leaves the active **Call** running, while the other **Account** stays untouched.
15. As a user, I want mid-call media upgrades (turning camera or screen share on/off, or Direct-to-Mixer escalation) to renegotiate cleanly without dropping audio, so that a voice call can become a video or screen-share session seamlessly.
16. As a user, I want group **Conversation** **Call**s and scheduled Org Teams meetings to use the same native **Call** engine and surface, while Meet, Zoom, Jitsi, Nextcloud Talk, BigBlueButton, and Personal Teams meetings stay on **MeetingStage**, so that Teams Org calls never open a duplicate window.

### Teams-Grade Audio Quality, Mute & Devices

17. As a user, I want outgoing Org **Call** audio to default to DeepFilterNet3 noise suppression (`Auto` with automatic WebRTC-NS fallback on CPU/frame-budget overrun or non-48 kHz headsets), so that background noise is suppressed to Teams quality.
18. As a user, I want an audio quality menu inside the **Call** controls to switch between `Auto` (DeepFilterNet3), `Low` (WebRTC NS), and `Off` (music mode), so that I can adapt to speech or music.
19. As a user, I want microphone and speaker pickers inside the audio menu plus an explicit **Geräte aktualisieren** trigger, so that newly plugged USB or Bluetooth headsets on Linux are discovered and selectable immediately.
20. As a user, I want the **Call** mute button to toggle both mute and unmute accurately and stay synchronized with server-forced mutes, so that I am never stuck muted in the UI.
21. As a user, I want a live network/call health indicator (quality level, RTT, packet loss) in the **Call** bar, so that I can spot connection degradation immediately.

### Live Video & Screen Sharing

22. As a user, I want to toggle my camera on or off during a **Call**, pick my camera device, and see a mirrored self-view preview, so that I can check my framing before and during video calls.
23. As a user, I want remote participant video streams rendered smoothly in GPUI without leaking GPU texture memory over long calls, so that a 30 fps 1:1 call stays fast and stable.
24. As a user, I want stale camera frames to expire cleanly when a participant pauses video while a static shared screen remains crisp until stopped, so that frozen camera tiles do not linger and slides stay readable.
25. As a user, I want to start and stop screen sharing mid-call using the Wayland desktop portal / PipeWire on Wayland (without triggering an unwanted portal prompt during menu hover) or screen/window selection on X11, so that Linux screen sharing works reliably.
26. As a user, I want a remote shared screen (`Screen`) rendered large with a compact camera strip above it rather than competing inside the same tile grid, so that code and documents stay legible.
27. As a user, I want Linux computer-audio sharing disabled in V1 rather than capturing my own call playout from the system monitor, so that remote participants never hear echo.

### Live In-Call Chat & Realtime

28. As a user, I want to send and read messages in the **Call**'s 1:1 **Conversation** while the **Call** is active, so that links and snippets exchanged during the conversation stay in the same **Hub** view.
29. As a user, I want incoming messages, typing hints, and **Presence** updates on my Org **Account** to stream in real time during and outside a **Call**, so that I never have to refresh manually.
30. As a user, I want incoming messages on the **Call**'s **Conversation** to increment an unread count on the `Chat` widget toggle when that widget is collapsed and clear it when expanded, so that I notice new messages without clutter.

### Modular In-Call Widget Cockpit & Person Companion (Variant B)

31. As a user, I want the active **Call** view to present a modular widget cockpit with three dockable slots (`Unten`, `Rechts ↑`, `Rechts ↓`) defaulting to `Chat` (`Unten`), `Mails` (`Rechts ↑`), and `Kalender` (`Rechts ↓`), so that conversation, mail history, and scheduling sit alongside video without tab switching.
32. As a user, I want quick toggle pills (`Chat`, `Mails`, `Kalender`) and a `Reset` action in the **Call** toolbar, plus a collapse button (`–`) on each widget header, so that I can hide any widget at any time.
33. As a user, I want collapsing a widget to automatically give its freed height or width to the **Call** media stage (or the remaining open right-column widget), expanding to 100% media stage when all three widgets are collapsed, so that screen sharing gets maximum space on demand.
34. As a user, I want to reposition or swap `Chat`, `Mails`, and `Kalender` across the three slots by dragging a widget header or using compact slot buttons, and have my widget open/slot layout remembered across restarts, so that the cockpit matches my workflow.
35. As a user, I want the `Mails` widget to resolve the active **Participant** to a **Person** and show their **MailMessage** history (with click-to-read body and attachment metadata, or the missing-identity notice when no email is known), so that prior email context is one glance away during the call.
36. As a user, I want the `Kalender` widget to show shared/matching **UnifiedEvent**s for the active **Participant**, my upcoming free slots, and a **Termin mit Person erstellen** action that opens the event editor prefilled with the **Participant**'s email, so that I can schedule follow-ups mid-call.
37. As a user, I want a **Participant** chip selector at the top of `Mails` and `Kalender` whenever a **Call** has multiple participants, so that I can inspect each participant's mail and calendar context cleanly.
38. As a user, I want to navigate freely to `Today`, `Kalender`, `Chats`, or `Settings` while a **Call** is active and see a compact active-**Call** top bar with **Zurück zum Call**, Mute/Unmute, and **Auflegen**, so that the rest of the **Hub** stays usable during long calls.

### Live Personal Search & Chat (Wave 1)

39. As a user, I want Personal **Account** **DirectoryPerson** search, **Conversation** listing, message history, and message sending to execute live against `teams.live.com` over the browser **Session**, so that my Personal Teams chats work alongside Org in Wave 1.
40. As a user, I want uncaptured Personal operations (calling, realtime push, presence, reactions, files, cards, edit, delete, typing, read receipts, **ScheduledMessage**s, **Channel**s) to fail openly with clear provider messages until Wave 2 capture completes.

## Implementation Decisions

- **Affected Crates:** Changes span `xbabel-core` (framework-free calling/media/device/video-buffer commands, events, and widget-layout config), `xbabel-store` (config persistence for the modular widget cockpit), `xbabel-teams` (live `session::CdpTransport`, `persist_msal_key()`, live `chatsvc` directory/1:1-creation/realtime, `CallEngine` transport + audio/video/screen-share bridge, Personal live page-fetch wiring), and `xbabel-app` (Tokio background runtime + GPUI event pump, `CallPictures` GPU image lifecycle, `HubController` state & unblocked `InCall` send, fixed mute toggle, toolbar `DirectoryPerson` search dropdown, modular Variant-B widget cockpit UI, and `Mails`/`Kalender` companion wiring).
- **In-tree Teams Engine (ADR-0019):** Build against `vendor/teams-engine` workspace members (`session`, `chatsvc`, `calling`) without forking `calling` for Hub-only seams.
- **Runtime & Media Seam (ADR-0019):** `xbabel-app` owns a background Tokio runtime and pumps `EngineEvent`, `CallUpdate`, and `RealtimeEvent` into `HubController` + `cx.notify()`. `xbabel-core` stays synchronous and free of Tokio, GPUI, and `calling` types, exchanging plain commands, state/health updates, device descriptors, `MicSettings`, and raw BGRA `VideoPicture` frames. `xbabel-app` owns `CallPictures` (converting BGRA frames into `RenderImage` and calling `cx.drop_image` on every replacement, `VideoStopped`, or hangup, expiring stale camera frames after 2.5 s while keeping `VideoKey::Screen` persistent).
- **Live Browser & Dual-Session Wiring:** Keep `TeamsSessionManager` (preserving `ProcessSpawner` testability). When a live Teams **Session** starts on its CDP port, construct `session::CdpTransport` handles — two (`session` + `poll_session`) for an Org **Account** driving `CallEngine::start`, and one for Personal page-fetch — and invoke `Session::persist_msal_key()` after sign-in so persistence stays inside the Chromium profile with zero plaintext token files on disk (ADR-0004 / ADR-0015).
- **Separate Trouter Realtime Instances:** Org chat realtime (`MessageEvent`, `TypingEvent`, `PresenceUpdate`) and `CallEngine` run on two independent `chatsvc::Realtime` instances distinguished by `InstanceNames`, keeping `calling` unmodified.
- **Unblocking In-Call Chat & Fixing Mute:** Remove the `SessionUse::InCall` send block in the Hub chat controller so sending into any **Conversation** (especially the active **Call**'s **Conversation**) succeeds during a **Call**. Replace the hardcoded mute-only UI call with a real toggle reading current mute state.
- **Wayland / Linux Media Rules:** Check `SharePicker` before enumerating share sources so Wayland (`WAYLAND_DISPLAY` set) uses `SharePicker::Portal` without prematurely invoking `list_share_sources()`. Trigger explicit `RefreshDevices` on call start and when opening the audio menu (since Linux `device_watch` is a no-op). Omit `BlurStage` and Linux `SetShareSound` in V1.
- **Modular Widget Cockpit State (from validated Variant B prototype):** Persist the 3-slot layout (`bottom`, `right_top`, `right_bottom`) and per-widget visibility in Hub configuration. Trimmed state shape validated in the prototype:

```rust
enum CompanionWidget { Chat, Mails, Kalender }
enum CockpitSlot { Bottom, RightTop, RightBottom }
struct WidgetPlacement { slot: CockpitSlot, open: bool }
// Default: Chat -> Bottom (open), Mails -> RightTop (open), Kalender -> RightBottom (open)
// Moving a widget into an occupied slot swaps slots with the existing occupant.
// Collapsing all widgets in a region (Bottom or Right column) reclaims 100% space for the media stage.
```

- **Org/Personal Parity Contracts:** Both Org and Personal **Account**s use the same `Hub` UI and **Provider** contracts. Wave 1 wires Org live calling + realtime chat and Personal live search/list/history/send; Personal calling/realtime remains explicitly gated until Wave 2 captures `teams.live.com` signaling, Trouter, and TURN.

## Testing Decisions

Tests assert observable behaviour at pre-agreed public seams and never reach into private fields of `calling`, `chatsvc`, `session`, or UI implementation internals:

1. **Primary Hub Seam (`HubController` with fake providers and injected live events):** Covers **DirectoryPerson** search dropdown filtering & live 1:1 resolution → direct Audio/Video **Call**, Org live vs. Personal Wave-2 gate, sending & receiving chat during `SessionUse::InCall`, unread count increment/clear on collapsed vs. open `Chat` widget, `Mails` and `Kalender` companion lookup + prefilled event editor trigger + group **Participant** chip switching, incoming ring banner (Audio/Video accept, reject, busy-Account replace, Quiet Hours), mute/unmute toggle, noise-suppression & device refresh commands, screen-share toggle, active-**Call** top bar on non-`Calls` pages, and Variant-B widget collapse/swap/reset + config persistence.
2. **Adapter Seam (`xbabel-teams` against fake `session::Transport` and fake calling transport):** Covers dual-`Session` (`session` + `poll_session`) creation, `persist_msal_key()` invocation, live `ThreadMembers::create_one_to_one`, separated `Realtime` `InstanceNames`, `CallCommand`/`CallUpdate`/`EngineEvent` mapping (including Wayland `SharePicker::Portal` gate, disabled Linux `SetShareSound`, and `VideoKey::Screen` vs. camera separation), and Personal live page-fetch vs. unresearched gate.
3. **Frame Lifecycle Seam (`CallPictures` in `xbabel-app`):** Covers `drop_image` invocation on every frame replacement, `VideoStopped`, and hangup, plus 2.5 s stale-frame expiry on camera streams while keeping `VideoKey::Screen` alive.

Prior art: existing headless `HubController` tests in `xbabel-app` and `FakeOrgCallTransport` / `MockTransport` provider tests in `xbabel-teams`. Live audio/video/PipeWire quality against real Teams tenants will be verified manually slice-by-slice after automated gates pass.

## Out of Scope

- Wave 2 Personal (`teams.live.com`) live calling, Trouter realtime, and ICE/TURN capture (specified immediately after Wave 1 lands).
- `BlurStage` (background blur / virtual backgrounds) and Linux `SetShareSound` (`parec @DEFAULT_MONITOR@` self-playout echo).
- Modifying or forking `vendor/teams-engine/crates/calling` for a shared Trouter socket.
- Breakout rooms, whiteboards, polls, live captions/transcripts, PSTN dial pad, and editing own **Presence**.
- Non-Teams platforms (Google Meet, Zoom, Jitsi, Nextcloud Talk, BigBlueButton stay on **MeetingStage** per ADR-0003).

## Further Notes

- Grounded in [ADR-0003](../../adr/0003-hybrid-calling-and-meeting-stage.md), [ADR-0004](../../adr/0004-multi-account-contexts-and-auth.md), [ADR-0007](../../adr/0007-person-centric-mail-history.md), [ADR-0015](../../adr/0015-teams-session-without-a-window.md), ADR-0018 (product record under `docs/adr/`), [ADR-0019 in-tree Teams Engine](../../adr/0019-in-tree-teams-engine.md), and [ADR-0019 live calling runtime](../../adr/0019-live-teams-calling-runtime-and-media-seam.md).
- Primary-source API audit: [teams-live-1to1-calling-and-chat.md](../../research/teams-live-1to1-calling-and-chat.md).
- Validated UI prototype (Variant B chosen): [call-stage-variants](../../../spikes/call-stage-variants/README.md).
- Wave 2 follow-up: run the two-account Personal `teams.live.com` capture spike and publish Spec 2 to bring Personal calling and realtime onto the same native pipeline.
