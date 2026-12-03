# 02: Direct-E-Mail in Chats und Today

**What to build:** Chats und die Ungelesen-Spalte auf **Today** zeigen bei einer Direct die E-Mail des anderen **Participant**s unter dem Titel, sobald sie bekannt ist. Gruppen und Directs ohne E-Mail haben keine Adresszeile. Das **Account**-Abzeichen bleibt das eigene.

**Blocked by:** 01

**Touches:** `crates/xbabel-app/src/ui_calendar.rs`, `crates/xbabel-app/src/controller/today.rs`

**Status:** ready-for-agent

- [ ] Der Hub zeichnet in Chats die Direct-**Participant**-E-Mail unter dem Titel, wenn die Zusammenfassung sie trägt.
- [ ] **Today**-Ungelesen zeigt dieselbe Direct-Adresszeile.
- [ ] Eine Gruppen-**Conversation** und eine Direct ohne E-Mail haben keine Adresszeile.
- [ ] Das **Account**-Abzeichen bleibt die eigene Identität.
- [ ] Headless-Hub-Tests mit einem Fake-`ChatProvider` decken Chats und **Today** ab, ohne Browser und ohne Token auf der Platte.
