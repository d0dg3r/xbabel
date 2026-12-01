# SIP Softphone via `rvoip-sip` (`NativeCall`)

Milestone 2 adds Hub-owned SIP/VoIP **Call**s distinct from Chromium **MeetingStage**. Signalling and audio use the existing Rust stack `rvoip-sip` (`Endpoint` API) behind `CallProvider`, living in a new workspace crate `xbabel-sip`. Credentials stay in the OS keyring (ADR-0004). Spike D (`spikes/sip-softphone`) validated a local UDP place → answer → mute → hangup loop on `rvoip-sip` 0.5.x.

## Considered Options

- **Write a SIP stack in-tree**: rejected; dialog/transaction/RTP complexity delays the daily driver and fights ADR-0003's hybrid boundary.
- **Parser-only crates (`rsip`) plus hand-rolled media**: rejected for the same reason; still owns RTP and dialog state.
- **`rvoip-sip` `Endpoint`**: accepted — softphone-shaped API (register, call, answer, mute, hangup, hold) maps to `CallProvider`; profiles cover local loopback and Asterisk UDP for later tickets.

## Consequences

- Softphone v1 is **audio-only** (G.711 + OS mic/speaker). No SIP video and no SIP↔WebRTC bridge in this milestone.
- Transport v1 is UDP with optional TCP to the registrar; TLS/`sips:` and TURN are later tickets. STUN may be optional per **Account**.
- Multiple SIP **Account**s of the same kind are First-Class (same rule as other providers). The Hub keeps a single active **Call** / **MeetingStage** borrow rule.
- Tray and global hotkeys are separate vertical slices after the SIP call path works; Quiet Hours reuse the existing per-**Context** windows for ringer and tray alerts.
- Feature specs live under `docs/specs/telephony-focus/` after this ADR.
