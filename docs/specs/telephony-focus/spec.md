# Feature Spec: Telephony & Focus (SIP Softphone, Tray, Hotkeys)

**Status:** ready-for-agent

## Problem Statement

xbabel already routes web meetings through **MeetingStage** and Org 1:1 Teams **Call**s through the page bridge, but desk phones and PBX extensions stay outside the Hub. The user still needs a separate softphone for SIP, cannot dial a **Person** from the same sheet used for mail, and has no tray or global hotkeys for mute/answer when the window is in the background. Quiet Hours already exist per **Context**, but they do not yet gate a native SIP ringer or tray alerts.

## Solution

Ship Milestone 2 as a Hub-owned SIP softphone behind `CallProvider` / `NativeCall` (ADR-0003, ADR-0008): crate `xbabel-sip` on `rvoip-sip` `Endpoint`, audio-only, multiple SIP **Account**s of the same kind, credentials in the OS keyring. Dial from a simple dialer and from **Person** phone numbers. Keep the single active **Call** / **MeetingStage** borrow rule. Then add a system tray and global hotkeys that respect the same Quiet Hours. Spike D (`spikes/sip-softphone`) already proved local UDP place → answer → mute → hangup.

## User Stories

1. As a user, I want to add a SIP **Account** in Settings (registrar, username, password, **Context**), so that my PBX extension lives beside calendars and Teams.
2. As a user, I want several SIP **Account**s of the same kind at once, so that Work and Personal (or two Work extensions) stay registered together.
3. As a user, I want the SIP password only in the OS keyring, so that `config.toml` never holds secrets.
4. As a user, I want the Hub to REGISTER each enabled SIP **Account** on UDP (optional TCP), so that I can receive calls without another softphone.
5. As a user, I want an incoming SIP call to ring in the Hub with Answer / Reject, so that I can take desk calls inside xbabel.
6. As a user, I want to place an outbound SIP call from a dialer (`sip:` / E.164), so that I can call numbers that are not yet on a **Person**.
7. As a user, I want to place a SIP call from a **Person** phone number, so that chat/mail identity and telephony stay connected.
8. As a user, I want **Person** records to carry optional phone numbers (from address books or manual entry), so that dial targets are discoverable.
9. As a user, I want Mute / Hangup on an active SIP **Call**, so that softphone basics match Teams Org call controls.
10. As a user, I want only one Hub media session at a time (**Call** or **MeetingStage**), so that devices and focus stay coherent.
11. As a user, I want Quiet Hours for the active **Context** to suppress SIP ringer and tray call alerts, so that focus rules stay consistent.
12. As a user, I want audio-only SIP in v1 (G.711 + OS mic/speaker), so that video stays on **MeetingStage** platforms.
13. As a user, I want optional STUN per SIP **Account** and no TURN in v1, so that LAN/Homelab works without carrier NAT complexity.
14. As a user, I want TLS/`sips:` deferred, so that UDP softphone lands before transport hardening.
15. As a user, I want a system tray icon showing Idle / Ringing / In Call, so that I see telephony state without focusing the window.
16. As a user, I want tray actions Answer / Reject / Mute / Hangup, so that I can control a call from the tray.
17. As a user, I want clicking the tray to focus the Hub window, so that I can open the dialer or person sheet quickly.
18. As a user, I want global hotkeys for Mute, Answer, and Hangup, so that I can control calls while in another app.
19. As a user, I want those hotkeys configurable and free of `Ctrl+K`, so that the command palette keeps its shortcut.
20. As a user, I want Settings to enable/disable each SIP **Account** like calendar sources, so that I control registration.
21. As a user, I want registration and call errors surfaced without wiping other Hub state, so that a bad PBX does not break calendar or chat.
22. As a user, I want Smart-Join SIP/`tel:` links on **UnifiedEvent**s to prefer the Hub softphone when a SIP **Account** is available, so that calendar telephony joins stay in-app.
23. As a user, I want Hold as a later softphone control after Mute/Hangup, so that v1 stays minimal.
24. As a user, I want no full PBX admin UI, CRM dialer, or call-recording product in this feature, so that the Hub stays a personal softphone.

## Implementation Decisions

- **ADR-0008:** `xbabel-sip` wraps `rvoip-sip` `Endpoint`; Hub wires it as `CallProvider`. **MeetingStage** stays Chromium-only.
- **Accounts:** SIP is a first-class **Account** / source row; multiple of the same kind (ADR-0004). Password via `SecretStore` only.
- **Transport v1:** UDP (+ optional TCP). TLS/`sips:` and TURN later; STUN optional per account.
- **Media:** Audio-only; map `EndpointCall` mute/hangup/answer/place onto existing `CallProvider` + `CallState`.
- **Borrow:** Active SIP **Call** blocks new **MeetingStage** join and vice versa (same single-session rule as Teams Org).
- **Person / dialer:** Optional phone numbers on **Person**; dialer accepts free-form `sip:` / E.164; outbound selects a SIP **Account** (default per **Context** when ambiguous).
- **Quiet Hours:** Reuse `work_quiet_hours` / `personal_quiet_hours` for ringer and tray call alerts.
- **Tray:** StatusNotifier/AppIndicator behind a platform trait; Idle / Ringing / In Call + Answer / Reject / Mute / Hangup; click focuses Hub.
- **Hotkeys:** Global bindings behind a platform trait; defaults Media-Keys / `Super+Shift+…`; configurable; never steal `Ctrl+K`.
- **Config:** Backwards-compatible `config.toml` fields with `#[serde(default)]`.

## Testing Decisions

Good tests assert Hub and provider behaviour only. They do not require a live PBX, write SIP passwords to disk, or claim global OS hotkeys in CI.

1. **Hub `CallProvider` seam (primary):** Fake provider covers register/dial/answer/reject/mute/hangup, single active **Call**, Quiet Hours gating of alerts, and borrow vs **MeetingStage** — including SIP **Account** selection and dial-from-**Person** number.
2. **`xbabel-sip` adapter seam:** Loopback / `Config::local` style integration (as Spike D) proves the adapter maps onto `CallProvider` without PBX credentials in CI.
3. **Person phone + dialer seam:** Normalize numbers, attach to **Person**, place via Hub without RTP assertions.
4. **Tray / Hotkeys seam:** Recording doubles for platform traits; no real StatusNotifier or global grab in automated tests.

Prior art: Teams chat/call Hub fakes, `UrlOpener` / `ProcessSpawner` recording doubles, Spike D `spikes/sip-softphone`.

## Out of Scope

- SIP video; SIP↔WebRTC bridging; SFU/MCU.
- TLS/`sips:` and TURN in the first softphone tickets (follow-ups).
- Full PBX/admin UI, BLF busy lamps, call park/transfer product flows beyond what `Endpoint` already exposes later.
- Replacing Teams Org **Call** media with native WebRTC (still page-bridge / ADR-0006).
- Consumer messengers; mail compose; Slack/Matrix (later milestones).
- Agent-placed autonomous calls (draft-only MCP rule remains).

## Further Notes

- Glossary: **Account**, **Call**, **CallProvider**, **Context**, **MeetingStage**, **NativeCall**, **Person**, **Participant**, **Session**.
- Spike pointer: `spikes/sip-softphone` (verdict yes).
- Tickets: `01` SIP account + register (frontier) → `02` inbound/outbound call → then `03` Person phones/dialer, `04` tray, and `05` hotkeys in parallel (all blocked by `02`).
