# 01: Personal 1:1 Audio aus der DirectoryPerson

**What to build:** **Anrufen** auf einem Personal-**DirectoryPerson**-Treffer startet einen Audio-1:1-**Call** auf der bestehenden Hub-**Call**-Oberfläche, sobald ein Personal-Call-Transport hängt. Ohne Transport bleibt das Wave-2-Hinweis sichtbar, und es öffnet sich keine **MeetingStage**. Ein Org-**Call** bleibt unverändert.

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-teams` (Personal-Call-Transport), `crates/xbabel-app` (Hub-Call-Aktionen)

**Status:** ready-for-agent

- [ ] Hub: **Anrufen** auf einem Personal-**DirectoryPerson**-Treffer mit hängendem Call-Transport zeigt den Audio-**Call** als wählend und dann verbunden.
- [ ] Hub: ohne Personal-Call-Transport bleibt der Wave-2-Hinweis, und es öffnet sich keine **MeetingStage**.
- [ ] Hub: ein Org-**DirectoryPerson**-**Anrufen** verhält sich wie bisher.
- [ ] Provider: der Personal-Call-Transport nimmt einen Audio-Start für eine 1:1-**Conversation** an und meldet den **Call**-Fortschritt.
- [ ] Headless-Test an der Hub-Naht für die beiden Hub-Punkte und an der Provider-Naht für den Transport.
