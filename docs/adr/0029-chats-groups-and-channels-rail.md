# Chats, Groups, and Channels Are Three Rail Icons

One Chats icon listed every **Conversation** and, under a heading, every **Channel**. A Direct, a Group, and a **MeetingChat** are different work, and a **Channel** is not a **Conversation**. The rail splits that stretch into three icons: **Chats** (Direct and bot), **Groups** (Group and **MeetingChat**), and **Channels**.

## Considered Options

- **One Chats list, Channels under a heading**: rejected. Each of the three lists has its own icon.
- **A fourth icon for MeetingChat only**: rejected. A **MeetingChat** shares the Groups list. The row keeps the mark «Meeting».
- **Hide Channels when the active Context has none**: rejected. The icon stays, including in Personal.
- **Put Personen between Chats and Groups**: rejected. Chats, Groups, and Channels stay one block. **Personen**, when that section is built, sits after Channels and before **Calls**. The line «directly after Chats, shortcut 4» in `docs/specs/people/` changes at that build.

## Consequences

- [ADR-0023](0023-icon-rail.md) still decides an icon-only rail, hover names, and the **Context** filter in the title bar. Its «six sections stay» clause is superseded for this split.
- **Personen** already ships. The order is Today, Calendar, Chats, Groups, Channels, **Personen**, **Calls**, Drafts, **Settings**, shortcuts 1–9. **Personen** keeps the hover names and people glyph it already has. Groups uses the people glyph as well.
- Hover names are «Chats» in both languages, «Gruppen» / «Groups», and «Kanäle» / «Channels». Glyphs are the existing speech bubble, Lucide `users`, and Lucide `hash`.
- Each icon opens the same message stream and composer and remembers its own **Conversation** or **Channel** and its own filter. Triage (All / Unread / Mentions) stays on Chats and Groups. Channels have a filter and no triage. A **Context** change hides rows; the remembered **Conversation** or **Channel** stays and shows only while its row is in the filter.
- The badge is the sum of unread counts on that icon's rows in the active **Context**, and is absent at zero.
- **Today** lists unread **Conversation**s only. A row opens the owning icon. «Alle Chats» is gone. The tray unread count still adds **Conversation**s and **Channel**s across every **Context**.
- People search stays on Chats and **Calls**. A **DirectoryPerson** opens Chats. A chat **DraftProposal** opens the owning icon. When that **Conversation** is the active **Call**, the Hub stays on **Calls** and opens the in-call chat panel. That panel stays on the **Call**. Direct call actions stay on a Direct.
- J/K, Ctrl+., send, refresh, summarise, translate, and the person card follow an open **Conversation** or **Channel** on all three icons. The older-chats line shows on Chats and Groups while Org pages are still arriving.
- The compact active-**Call** bar also shows on Groups and Channels.
- Launch restores the last of these icons. A stored value the Hub does not know still opens Today. Settings can choose Groups and Channels.
