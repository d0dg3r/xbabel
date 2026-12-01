# 03: Conversation Thread, Send, Mark Read, and Message Notification

**What to build:** Opening a **Conversation** shows the latest message page once its **Session** is on the Teams client, marks it read, and sends plain text. A failed send keeps the cached list and shows the error. New messages raise the unread count even during quiet hours. Sound and the desktop notification follow that **Context**'s quiet hours.

**Blocked by:** 02: Live Conversation List, Presence, and Session Start

**Status:** ready-for-agent

- [ ] Opening a **Conversation** with the **Session** on the Teams client shows only the latest page the client already has, and marks the **Conversation** read.
- [ ] With the **Session** down, or while it is not on the Teams client, the cached list stays and the thread waits.
- [ ] Plain text sends through the **Session**. A failed send keeps the list and surfaces the error.
- [ ] A new message increments unread during quiet hours. Sound and the desktop notification are suppressed during that **Context**'s quiet hours. The badge stays.
- [ ] Hub tests use a fake `ChatProvider`. The Teams adapter proves the latest page, send, and mark-read against loopback CDP, with no browser and no tokens on disk.
