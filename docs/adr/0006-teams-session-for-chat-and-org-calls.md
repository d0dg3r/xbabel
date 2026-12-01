# Teams Session for Chat and Org Calls

Teams chat and Teams Org **Call**s in the Hub ride the existing per-**Account** Chromium **Session**. The Hub owns the lists, the thread, and the call controls. Media and Teams traffic stay inside that **Session**, and tokens stay in the page. A native WebRTC stack remains the later replacement named in ADR-0003 and is not part of this milestone.

## Considered Options

- **Native Rust WebRTC for Teams Org calls now**: rejected because the Teams calling protocol is not a stable public client API, and building it would delay a usable Chats and Calls rail.
- **Microsoft Graph for chat**: rejected because the **Session** often holds an encrypted cache or a token aimed at Teams rather than Graph chat, while the page itself can already read and send.
- **A second Chromium per Account for meetings**: rejected because the profile lock already allows one process per partition, and a second process would split the **Session**.

## Consequences

- Each Teams **Account** has one Chromium. A connected Org **Call** blocks a Teams meeting join on that **Account**. Otherwise a Teams meeting borrows the **Session** and shows it as a **MeetingStage**. Leaving that stage returns the **Session** to the Teams client.
- While the **Session** is borrowed, history, send, and placing a **Call** wait for that **Account**. The other **Account** keeps running. An incoming **Call** during the borrow shows in the **MeetingStage**.
- Teams Personal uses the same borrow rule and exposes chat only. Org **Call**s are 1:1. SIP stays Milestone 2.
