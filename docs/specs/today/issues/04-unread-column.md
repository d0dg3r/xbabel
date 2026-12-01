# 04: Unread column

**What to build:** **Today** shows a column of unread **Conversation**s beside the agenda. Only conversations with an unread count appear, in title order, at most five, filtered by the active **Context**. Each row shows title, account badge, unread count, and the latest line. From the sixth unread conversation the column adds «Alle Chats», which opens the Chats section. Clicking a row opens Chats on that **Conversation**. With nothing unread the column stays and says «Nichts ungelesen». No activity timestamp is added.

**Blocked by:** 01: Today is the landing section

**Status:** ready-for-agent

- [ ] The column lists **Conversation**s with `unread_count > 0`, title order, active **Context**, capped at five.
- [ ] Each row exposes title, account badge, unread count, and the latest line.
- [ ] A sixth unread **Conversation** adds an action that opens the Chats section.
- [ ] Five or fewer unread **Conversation**s do not add that action.
- [ ] Choosing a row opens Chats on that **Conversation**.
- [ ] Zero unread is an empty column, not a missing one.
