# 09: Few frames per second and chatsvc throttling during a Call

**What to build:** Find out why the **Hub** drew only 2–6 frames per second, with gaps of up to 4.3 s, during the real Teams Org **Call** measured in [07](07-call-chat-without-network-in-render.md), although each frame drew in 6–9 ms (p95). Find out also whether the background loads of 07 and 08 add to the chatsvc answer `HTTP 429 Throttled (10 per minute)` seen twice in that **Call**. Measure first, as in [02](02-attribute-the-cost.md); a fix gets its own ticket once the cause is named. See [spec](../spec.md).

**Blocked by:** None (can start immediately).

**Touches:** none committed until the cause is named (debug probes are removed)

**Status:** needs-triage

- [ ] The frame rate during a real Teams Org **Call** with video is measured per **HubSection**, and the comment says whether the gaps are waiting for repaints that nobody requests (the **Hub** idle) or work outside drawing.
- [ ] The chatsvc requests during a **Call** are counted per minute and per caller (history load of 07, read receipts of 08, the rest), and the comment says whether xbabel's own requests exceed the 10 per minute that chatsvc names.
- [ ] `git grep DEBUG-` finds nothing new.

## Comments

- 2026-12-11: Cut from the comments of 07. Only 2–6 frames per second were drawn, with gaps up to 4.3 s, while the owner saw the video and judged the **Call** good. A low rate is not slow by itself: GPUI draws only on request. Whether pictures stop requesting repaints, or the UI loop waits on something else, is not measured. The synthetic load of 01 drew about 35–90 frames per second in every **HubSection** (363–792 frames in 9 s each), with the frame probe requesting every frame, so it does not reproduce this; it needs a real **Call**.
