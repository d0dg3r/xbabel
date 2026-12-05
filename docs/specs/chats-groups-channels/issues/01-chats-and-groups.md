# 01: Chats and Groups

**What to build:** The rail gains Groups after Chats. Chats lists Direct and bot **Conversation**s. Groups lists Group and **MeetingChat**, and a **MeetingChat** row keeps the mark «Meeting». Hover names are «Chats» in both languages and «Gruppen» / «Groups». Chats keeps the speech-bubble glyph. Groups uses the people glyph. Shortcuts run 1–7, with Groups on 4, and are ignored while a text input is focused. Each icon badges the sum of unread counts on its own rows in the active **Context**, and shows no badge at zero. A Direct row still shows the other **Participant**'s email when known, and the **Account** badge stays.

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-core/src/domain.rs`, `crates/xbabel-app/src/controller/mod.rs`, `crates/xbabel-app/src/controller/chats.rs`, `crates/xbabel-app/src/controller/frame.rs`, `crates/xbabel-app/src/controller/startup.rs`, `crates/xbabel-app/src/ui_calendar.rs`, `crates/xbabel-app/src/main.rs`, `crates/xbabel-app/src/surface.rs`, `assets/icons/lucide/users.svg`

**Status:** ready-for-agent

- [ ] The **Hub** rail order is Today, Calendar, Chats, Groups, **Calls**, Drafts, **Settings**, with shortcuts 1–7. Groups is «Gruppen» / «Groups» and the people glyph. Chats stays «Chats» and the speech bubble. A focused text input ignores the digits.
- [ ] Chats lists only Direct and bot **Conversation**s. Groups lists only Group and **MeetingChat**. A **MeetingChat** row keeps «Meeting». A Direct keeps the other **Participant**'s email when known. The **Account** badge stays the user's own identity.
- [ ] The Chats badge is the sum of unread counts on its rows in the active **Context**. The Groups badge is the sum on its rows. Zero shows no badge.
- [ ] Storing Groups as the launch section reads back as Groups. A stored launch value the **Hub** does not know still opens Today.
- [ ] Headless test on `HubController`. No window.
