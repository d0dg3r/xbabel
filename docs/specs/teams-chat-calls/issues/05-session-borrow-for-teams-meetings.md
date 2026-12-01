# 05: One Session for Chat, Call, and Teams Meeting

**What to build:** Each Teams **Account** keeps a single Chromium **Session**. A connected **Call** blocks a Teams meeting join on that **Account**. Otherwise the meeting borrows the **Session** and appears as a **MeetingStage**. History, send, and placing a **Call** wait, and the cached list stays. An incoming **Call** during the borrow shows in the **MeetingStage**. Leaving the stage returns the **Session** to the Teams client. The Personal **Account** follows the same borrow rule and still has no native **Call**. The other **Account** keeps working.

**Blocked by:** 03: Conversation Thread, Send, Mark Read, and Message Notification; 04: Teams Org 1:1 Call

**Status:** ready-for-agent

- [ ] A second Chromium for the same **Account** partition is refused.
- [ ] With a connected **Call**, a Teams meeting join on that **Account** is refused until hangup. Non-Teams meetings still use their own **MeetingStage**.
- [ ] With no **Call**, a Teams meeting join borrows the **Session**, shows it as a **MeetingStage**, and pauses history, send, and placing a **Call** for that **Account**. The cached list stays.
- [ ] An incoming **Call** during the borrow surfaces in the **MeetingStage** and does not add a second Hub banner.
- [ ] Leaving the borrowed **MeetingStage** returns the **Session** to the Teams client so history and send work again.
- [ ] The Personal **Account** borrows the same way and still exposes no native **Call**. The other **Account** is unaffected.
- [ ] Hub tests cover the borrow rules with fakes and the shared profile lock. No real browser starts, and no tokens are written to disk.
