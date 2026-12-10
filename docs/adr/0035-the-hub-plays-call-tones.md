# The Hub Plays Call Tones

Every **Call** was silent. No **CallTone** played on any path, and the incoming **Ringtone** was computed but never reached a speaker. The **Hub** now plays the **Ringtone** and every **CallTone** itself, on the **Call**'s speaker, through the same computer seam that the **DeviceCheck** uses (PipeWire). A **Call** sounds the same whatever **Account** carries it.

## Considered Options

- **Each Provider plays its own tones (libwebrtc for Teams Org, the Teams page for Teams Personal):** rejected. The paths would sound different. Teams Org applies the speaker only after the **Call** connects, and the Teams Personal window ignores **HubCallDevices**, so the ringback would reach the wrong headset or none.
- **A Rust audio library in the Hub:** rejected for now. The PipeWire tools already sit behind the computer stand-in from [ADR-0029](0029-computer-lists-call-devices.md), and the tones are short PCM the **Hub** renders itself.

## Consequences

- The tones follow CEPT at 425 Hz. The ringback plays 1 s on and 4 s off until the **Call** connects or ends. The busy tone plays 0.5 s on and 0.5 s off for three cycles. The end tone is three short pips. The level is fixed.
- A tone from the network takes the ringback's place only when it actually reaches the user's speaker: SIP 183 early media once rvoip carries SIP. Teams `noRingBack` does not count while the Teams engine plays no early media, so the **Hub** plays the ringback then (amended 2026-12-10 after a federated callee rang in silence).
- **QuietHours** and the **Hub** notification sound switch silence the **Ringtone**. Neither silences a **CallTone**, because a **CallTone** reports on a **Call** the user is in, not on something new.
- Automated tests drive the **Hub** controller with a stand-in computer and check which tone starts and stops. Hearing a tone stays a manual check. A ticket that promises the **Hub** plays a sound is not done until that check passes.
- The feature spec is [`call-tones`](../specs/call-tones/spec.md).
- Amended 2026-12-10: the Teams Personal page keeps playing its own **Ringtone** and ringback (the exception in the [`call-tones`](../specs/call-tones/spec.md) spec), but its own end sound `Teams_Call_Ended.mp3` is silenced on the page, so end tone and busy tone come from the **Hub** only.
