# 05: Phase 2 — Chat Max-Measure

**What to build:** Chat-like reading surfaces in the **Hub** place transcript and compose inside the content max-measure (~920) centred in the stage while rail / titlebar / stage chrome stay edge-to-edge. `surface` already declares chat-like reading as **max-measure**; this ticket wires the Chat section to that policy. Raw protocol XML in timelines stays a separate bug and is not fixed here.

**Blocked by:** 02 · Shell verdrahten — Fill + Min-Fenster

**Status:** ready-for-agent

- [ ] `surface` continues to mark chat-like reading as **max-measure** with the Variant B content max-measure token.
- [ ] Hub Chat transcript / compose content respects that max-measure while shell chrome remains full-bleed.
- [ ] Headless tests at the `surface` seam own the measure policy; Chat wiring consumes it and is not a second geometry seam.
- [ ] Raw chat protocol XML rendering is explicitly out of scope for this ticket.
