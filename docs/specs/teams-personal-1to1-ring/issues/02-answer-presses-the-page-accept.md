# 02: Annehmen nimmt den Personal-Call wirklich an

**What to build:** Bug vom 2026-12-09. Ein eingehender Teams-Personal-1:1-**Call** klingelt im **Hub**. Annehmen im **Hub** holt das Teams-Personal-Seitenfenster hervor, aber der **Call** wird nicht angenommen. Ausgehende Personal-**Call**s und Ablehnen im anderen Client funktionieren. Teams Org ist nicht betroffen. See [spec](../spec.md).

**Blocked by:** None (can start immediately)

**Touches:** `crates/xbabel-teams/src/personal_call.rs`, `crates/xbabel-app/src/controller/chats/tests/personal_call_rings.rs`, `crates/xbabel-teams/tests/personal_live_signalling.rs`

**Status:** done

- [x] Hub: Annehmen auf dem Incoming-Banner eines Personal-`progress`-Frames mit `groupChat.threadId` drückt «Accept with audio» auf der Personal-Seite, auch wenn Skype flightproxy einen `conv/…`-Post mit dieser Chat-ID ablehnt. Getestet über `HubController::answer_call` mit dem echten `LivePersonalCallTransport`.
- [ ] **Manual:** Ein eingehender Teams-Personal-1:1-**Call** wird über Annehmen im **Hub** angenommen, und beide Seiten hören sich. Ergebnis unter `## Comments`.

## Comments

2026-12-09: Bestätigte Hypothese (am Code und im Hub-Test; dass flightproxy die Chat-ID ablehnt, folgt aus der Capture in `spikes/teams-personal-calling-capture`, live nicht gemessen). Der Trouter-Frame eines Personal-Rings trägt `groupChat.threadId` (die `19:`-ID des 1:1-Chats), und `ingest_incoming_progress` merkt sie sich als `conversation_id`. `LivePersonalCallTransport::answer_with_media` postete damit vor dem Klick `cp/conv.skype.com/conv/19%3A…/updateEndpointMetadata`. Eine `conv/…`-ID bei flightproxy ist die ID des **Call**s, nicht die des Chats; der Post scheitert, und `?` brach das Annehmen ab, bevor «Accept with audio» auf der Seite gedrückt wurde. Der Hub-Test-Double antwortete auf jeden Post mit 200 und zeichnete den Accept-Klick nicht auf, deshalb blieb der Fehler grün. Rot: `answering_a_personal_ring_presses_accept_on_the_page_when_flightproxy_refuses_the_chat_id` (Panic «Annehmen must press Accept on the Personal page»). Fix: Annehmen drückt nur noch den Accept der Seite; die Seite postet ihre Endpoint-Metadaten selbst auf der richtigen `conv`-ID.

Offen, nur live prüfbar: ob das Seiten-Label «Accept with audio» im laufenden `teams.live.com` stimmt und ob `run_page_script` die klingelnde Seite trifft. Derselbe Fehlertyp steckt in Ablehnen und Auflegen: beide posten `conv/19%3A…/leave` mit der Chat-ID, solange eine gemerkt ist. Nicht in diesem Ticket geändert.
