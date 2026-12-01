# 06: Live session in the slot

**What to build:** While a **Call** or **MeetingStage** is active, the slot shows that session instead of the next **UnifiedEvent**, even when the session's **Account** is outside the active **Context**. A **Call** uses the same actions as the call banner for its `CallState` (answer and reject while ringing, mute and hangup while dialing or connected). A **MeetingStage** shows its title, that it is running, and Leave («Verlassen»). If both are active, the **Call** owns the slot and the **MeetingStage** stays as a second line with Leave. When the **Call** ends, the **MeetingStage** becomes the slot. When no session remains, the next **UnifiedEvent** returns. Clicking the live slot background does not join a meeting. **Today** shows neither the 5-minute reminder banner nor the stage bar. Other sections keep both. Desktop notification and Quiet Hours are unchanged.

**Blocked by:** 03: Next-event slot

**Status:** ready-for-agent

- [ ] An active **Call** occupies the slot outside the **Context** filter and exposes the existing call actions for its state.
- [ ] An active **MeetingStage** occupies the slot with Leave when no **Call** is active.
- [ ] A **Call** and a **MeetingStage** together show the **Call** first and the **MeetingStage** as a second line with Leave.
- [ ] Ending the **Call** leaves the **MeetingStage** in the slot. Ending the last session restores the next **UnifiedEvent**.
- [ ] The live slot does not join a meeting when its background is activated.
- [ ] **Today** suppresses the reminder banner and the stage bar. Other sections still expose them.
