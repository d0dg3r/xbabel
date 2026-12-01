# 04: System Tray

**What to build:** A StatusNotifier/AppIndicator tray shows Idle / Ringing / In Call, offers Answer / Reject / Mute / Hangup, and focuses the Hub on click — behind a platform trait with a recording test double.

**Blocked by:** 02 — Inbound/Outbound Softphone Call

**Status:** ready-for-agent

- [ ] Tray state tracks Hub call state (Idle / Ringing / In Call).
- [ ] Tray actions invoke the same Hub call controls as the in-app UI.
- [ ] Clicking the tray focuses/raises the Hub window (platform seam).
- [ ] CI uses a recording tray double; no real StatusNotifier required in tests.
