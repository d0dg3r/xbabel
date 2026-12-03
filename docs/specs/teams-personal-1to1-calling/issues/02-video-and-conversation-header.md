# 02: Video und Anrufen aus der 1:1-Conversation

**What to build:** **Video** auf einem Personal-**DirectoryPerson**-Treffer startet den 1:1-**Call** mit Kamera. Im Kopf einer Personal-1:1-**Conversation** gibt es **Anrufen** und **Video**. Eine Personal-Gruppen-**Conversation** bietet keine **Call**-Aktion.

**Blocked by:** 01 — Personal 1:1 Audio aus der DirectoryPerson

**Touches:** `crates/xbabel-app` (Hub-Call-Aktionen), `crates/xbabel-teams` (Personal-Call-Transport)

**Status:** ready-for-agent

- [ ] Hub: **Video** auf einem Personal-**DirectoryPerson**-Treffer startet den **Call** mit Kamera.
- [ ] Hub: der Kopf einer Personal-1:1-**Conversation** bietet **Anrufen** und **Video** und startet den **Call**.
- [ ] Hub: eine Personal-Gruppen-**Conversation** bietet keine **Call**-Aktion.
- [ ] Provider: der Personal-Call-Transport unterscheidet Audio- und Video-Start.
- [ ] Headless-Test an der Hub-Naht für Treffer, 1:1-Kopf und Gruppe, und an der Provider-Naht für Audio gegen Video.
