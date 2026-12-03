# 05: Org-Paging und Profil-E-Mail

**What to build:** Der Org-Teams-**Provider** liefert dem Hub die nächste ältere Seite bis fünfmal fünfzig **Conversation**s. Directs bekommen die E-Mail des anderen **Participant**s aus einem Profil-Batch der Peer-MRIs. Die eigene MRI des **Account**s ist ausgeschlossen. Das speist dasselbe «Weitere laden…» wie Ticket 04.

**Blocked by:** 01, 04

**Touches:** `crates/xbabel-teams/src/org_chat.rs`, `crates/xbabel-app/src/controller/chats.rs`

**Status:** ready-for-agent

- [ ] Der Org-Teams-**Provider** holt beim Sync nur die erste chatsvc-Seite.
- [ ] «Weitere laden…» folgt `backwardLink` und stoppt nach fünf Seiten oder ohne weiteren Link.
- [ ] Pro geladener Seite setzt ein Profil-Batch die Direct-**Participant**-E-Mail. Die eigene MRI des **Account**s ist ausgeschlossen.
- [ ] Meeting-Chats bleiben aus der **Conversation**-Liste. **Channel**s bleiben eine eigene Liste.
- [ ] Ein fehlgeschlagener Profil-Batch oder eine fehlgeschlagene Seite lässt schon gelistete **Conversation**s stehen.
- [ ] Headless-Tests am Org-**Provider** und an der Hub-Verdrahtung decken Paging, Cap, Self-Ausschluss und E-Mail ab, ohne Browser und ohne Token auf der Platte.
