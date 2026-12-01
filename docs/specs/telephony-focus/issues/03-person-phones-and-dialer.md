# 03: Person phones + Dialer

**What to build:** **Person** carries optional phone numbers; a simple dialer accepts `sip:` / E.164; either path places an outbound SIP **Call** on a chosen SIP **Account** (default per **Context** when ambiguous).

**Blocked by:** 02 — Inbound/Outbound Softphone Call

**Status:** ready-for-agent

- [ ] Phone numbers can attach to a **Person** (address-book sync and/or manual) and normalize for dial.
- [ ] Dialer free-form input places a call via an enabled SIP **Account**.
- [ ] Person-sheet / participant affordance can dial a listed number without leaving the Hub.
- [ ] Tests cover selection/normalization without asserting RTP audio.
