# 03: Verlauf, Senden, Gelesen

**What to build:** Eine Org-**Conversation** öffnet die letzten Nachrichten. Senden und Gelesen funktionieren. Ein Fehler lässt die Liste stehen. Ruhezeiten dämpfen Ton und Hinweis; das Abzeichen steigt trotzdem.

**Blocked by:** 02

**Status:** ready-for-agent

- [ ] Öffnen einer Org-**Conversation** lädt die letzte Seite Nachrichten, sobald die **Session** steht.
- [ ] Plain-Text-Senden und Mark-Read laufen über den **Provider**.
- [ ] Ein Provider-Fehler lässt den Cache stehen und erscheint im **Hub**.
- [ ] Ruhezeiten unterdrücken Ton und Desktop-Hinweis; das Ungelesen-Abzeichen steigt weiter.
- [ ] Headless-Tests decken Verlauf, Senden, Fehler und Ruhezeiten ab.
