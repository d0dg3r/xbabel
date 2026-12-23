# 15: Owner live check

**What to build:** The owner checks with real **Account**s and devices what no headless test can show.

**Blocked by:** 01, 02, 03, 05, 07, 08, 09, 11, 12, 13, 17, 18 for the first part. The second part can start immediately.

**Touches:** none (owner check)

**Status:** ready-for-human

After the tickets:

- [ ] Sign-in open behind another window, click the start control: the window comes to the front and the typed text is still there (01). If the sign-in opened a popup, the popup is in front.
- [ ] **Call** with several cameras and audio devices in a small window: every entry can be reached (02). In an audio-only **Call** with the chat below, the menu opens downward over the chat.
- [ ] Teams Personal **Conversation** with an attached picture and one pasted into the text: both show, also right after a start of the **Hub** (08).
- [ ] Teams Org and Personal: a **Conversation** whose last message is only a picture, only a file, or deleted says so in the list (07).
- [ ] A large photo and a GIF in a **Conversation** look sharp on the owner's display, also after moving the window to a display with another scale (05).
- [ ] Start a summary and keep typing elsewhere until **Drafts** opens: is the jump welcome, or should a notice do (03)?
- [ ] Smallest window with list and inspector open: the title is readable, and the «…» menu of the header looks right and runs its actions (11).
- [ ] An external person who never signed in shows no «Offline»; a colleague who closed Teams does (09).
- [ ] Select in the composer, middle-click in a terminal, and the other way round (12).
- [ ] Click a link copied with «Link kopieren» in Teams, once from Org and once from Personal: the message shows in the **Hub** (13). Note the host of the Personal link; `teams.live.com` opens in the browser today.
- [ ] Send three lines with one empty line between them to a Teams Org and a Teams Personal **Conversation**: Teams shows them the same way (17).
- [ ] Open a long **Conversation**: the newest message is in view (18).

Open questions, each answer decides about a follow-up ticket:

- [ ] Teams Personal chat with yourself: are name and picture yours? (`5d275d39`)
- [ ] Dictation or a screen reader: does it see the composer as a text field? (`87892d78`)
- [ ] Scroll a long list with `XBABEL_FRAME_PROBE` set: do frames drop? (`32061fc6`)
- [ ] A voice message as last message: what does the row show, and what does the stream show?
