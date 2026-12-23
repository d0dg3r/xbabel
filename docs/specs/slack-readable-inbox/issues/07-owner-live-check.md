# 07: Owner live check

**What to build:** The owner reconnects the existing Slack **Account** with a classic user token and confirms IMs on **Chats** and private Slack channels on **Gruppen**.

**Blocked by:** 02 Offline boot, reauth, duplicate, Slack sentences; 04 Unread and latest line in the background; 05 Readable open Conversation; 06 Open Conversation refreshes every minute

**Touches:** none (owner check)

**Status:** ready-for-human

- [ ] Owner reconnects Slack **Account** «Desaster Base» with a classic `xoxp-` user token (reauth or equivalent). The stored secret is no longer an App-Level token. Config user id is a Slack user id, not a channel id.
- [ ] Owner opens **Chats** with **Context** All or Personal and sees Slack Directs with **Participant** names, unread, and latest line.
- [ ] Owner opens **Gruppen** and sees Slack MPIMs and private Slack channels with readable titles. Public Slack channels are absent. **Channels** does not list those Slack rows.
- [ ] Owner opens one Slack **Conversation**, reads sender names, and can send plain text.
