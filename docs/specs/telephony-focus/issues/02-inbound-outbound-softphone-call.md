# 02: Inbound/Outbound Softphone Call

**What to build:** With a registered SIP **Account**, the user can place and receive audio **Call**s in the Hub: Dialing / Ringing / Connected / Ended, Answer, Reject, Mute, Hangup. Single active **Call**; borrow vs **MeetingStage**; Quiet Hours suppress the ringer/alerts for the active **Context**.

**Blocked by:** 01 — SIP Account + Register

**Status:** ready-for-agent

- [ ] Outbound place and inbound answer/reject work through `CallProvider` (fake in Hub tests; adapter loopback for SIP).
- [ ] Mute and Hangup work on an active SIP **Call**.
- [ ] A second **Call** or **MeetingStage** join is blocked while one media session is active (and vice versa).
- [ ] Quiet Hours for the **Context** gate ringer/tray-bound alerts without dropping the underlying registration.
