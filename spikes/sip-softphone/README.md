# Spike D — SIP softphone (`rvoip-sip`)

Throwaway probe. Not part of the Cargo workspace. Question: can `rvoip-sip` `Endpoint` register/call with a shape that maps to xbabel `CallProvider` / `NativeCall` (ADR-0003) without inventing a SIP stack?

## Verdict

**Yes (local loopback).** A single-process Alice/Bob UDP call over `Endpoint` + `EndpointProfile::Custom(Config::local(..))` completes place → answer → mute → hangup. That is enough to lock `xbabel-sip` on `rvoip-sip` `0.5.x` for Milestone 2 softphone v1 (audio-only).

Not proven in this spike (follow-ups for tickets / live lab):

- Digest REGISTER against a real PBX (`EndpointProfile::AsteriskUdp` / `LanPbx`)
- OS microphone/speaker path (crate examples cover audio roundtrip separately)
- TLS / `sips:` (explicitly deferred)
- STUN / NAT (optional, deferred TURN)

## Mapping to Hub contracts

| Hub / `CallProvider` | `rvoip-sip` `Endpoint` |
| --- | --- |
| place / dialing | `call_and_wait(target, timeout)` |
| answer incoming | `wait_for_incoming` → `answer` |
| mute | `EndpointCall::mute` |
| hangup | `hangup_and_wait` |
| hold (later) | `hold` / resume |

Multiple SIP **Account**s stay First-Class: one `Endpoint` (or peer) per account, Hub single active **Call** borrow rule unchanged.

## How to re-run

```bash
cd spikes/sip-softphone
cargo run
```

No credentials. Loopback only (`127.0.0.1:15070` / `15071`).

## Capture

Validated decision lands in ADR-0008 + Feature Spec `telephony-focus` after this spike. Code here stays throwaway.
