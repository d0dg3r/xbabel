# 04: Hub «Weitere laden…»

**What to build:** Der Hub startet jede Teams-**Conversation**-Liste auf Seite 1. «Weitere laden…» hängt die nächste Seite an, pro **Account** bis zum Cap. Refresh setzt auf Seite 1 zurück. Bei **Context** All lädt ein Klick jeden **Account** mit Rest-Cap. Personal ohne nächste Seite zeigt den Knopf nicht. Ein Fehler lässt die schon gelisteten **Conversation**s stehen.

**Blocked by:** 01

**Touches:** `crates/xbabel-app/src/controller/chats.rs`, `crates/xbabel-app/src/ui_calendar.rs`

**Status:** ready-for-agent

- [ ] Der Hub zeigt nach dem Sync nur die erste Seite und bietet «Weitere laden…», wenn ein sichtbarer **Account** eine nächste Seite unter dem Cap hat.
- [ ] Ein Klick hängt die nächste Seite an. Bei **Context** All gilt das für jeden **Account** mit Rest-Cap. Work und Personal laden nur **Account**s in diesem **Context**.
- [ ] Nach fünf Seiten oder ohne nächste Seite verschwindet «Weitere laden…» für diesen **Account**.
- [ ] «Chats aktualisieren» setzt jeden **Account** auf Seite 1 und verwirft die nachgeladene Tiefe.
- [ ] Ein Personal-**Account** ohne nächste Seite zeigt den Knopf nicht.
- [ ] Ein fehlgeschlagener Nachlade-Versuch behält die schon gelisteten **Conversation**s und zeigt den Fehler.
- [ ] Der **Context**-Filter gilt auch für nachgeladene Zeilen. Die Befehlspalette sucht weiter nur **UnifiedEvent**s.
- [ ] Headless-Hub-Tests mit Fake-`ChatProvider`s decken Anhängen, Cap, Refresh, **Context** und Fehler ab, ohne Browser und ohne Token auf der Platte.
