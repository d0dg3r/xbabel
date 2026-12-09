# 02: Annehmen nimmt den Personal-Call wirklich an

**What to build:** Bug vom 2026-12-09. Ein eingehender Teams-Personal-1:1-**Call** klingelt im **Hub**. Annehmen im **Hub** holt das Teams-Personal-Seitenfenster hervor, aber der **Call** wird nicht angenommen. Ausgehende Personal-**Call**s und Ablehnen im anderen Client funktionieren. Teams Org ist nicht betroffen. See [spec](../spec.md).

**Blocked by:** None (can start immediately)

**Touches:** `crates/xbabel-teams/src/personal_call.rs`, `crates/xbabel-teams/src/personal_call/page_reads.rs`, `crates/xbabel-app/src/controller/chats/call_media.rs`, `crates/xbabel-app/src/controller/call.rs`, `crates/xbabel-app/src/controller/chats/tests/personal_call_rings.rs`, `crates/xbabel-teams/tests/personal_live_signalling.rs`

**Status:** done

- [x] Hub: Annehmen auf dem Incoming-Banner eines Personal-`progress`-Frames mit `groupChat.threadId` drückt «Accept with audio» auf der Personal-Seite, auch wenn Skype flightproxy einen `conv/…`-Post mit dieser Chat-ID ablehnt. Getestet über `HubController::answer_call` mit dem echten `LivePersonalCallTransport`.
- [x] Hub: Annehmen eines klingelnden Personal-**Call**s startet die Teams-Personal-**Session** nicht neu (kein Wechsel von windowless auf Fenster, also auch kein Zurückwechseln nach dem **Call**). Der **Call** bleibt auf der Seite, die geklingelt hat. Getestet über `HubController::answer_call` mit dem Recording-Spawner der **Session**-Laufzeit.
- [x] Hub: Nach Annehmen zeigt der Banner Wählen, nicht Verbunden. Verbunden erst, wenn die Personal-Seite den **Call** meldet (sie zeigt Hang up und kein Accept mehr). Verschwinden die Call-Controls der Seite, endet der **Call** im **Hub**.
- [x] Hub: Auflegen eines angenommenen Personal-**Call**s drückt Hang up auf der Seite, die ihn hält, auch wenn der Ring-Frame eine `19:`-Chat-ID trug. Ablehnen drückt Decline call. Keine `conv/19%3A…/leave`-Post mehr mit der Chat-ID.
- [x] Hub: Zeigt die Seite direkt nach Accept kurz keine Call-Controls, bleibt der angenommene **Call** im **Hub** stehen und wird verbunden, sobald die Seite Leave zeigt. Erst ohne Controls nach dem **Call** (oder länger als `ACCEPT_GAP_READS` Seiten-Reads am Stück) endet er.
- [x] **Manual:** Ein eingehender Teams-Personal-1:1-**Call** wird über Annehmen im **Hub** angenommen, und beide Seiten hören sich. Ergebnis unter `## Comments`.

## Comments

2026-12-09: Bestätigte Hypothese (am Code und im Hub-Test; dass flightproxy die Chat-ID ablehnt, folgt aus der Capture in `spikes/teams-personal-calling-capture`, live nicht gemessen). Der Trouter-Frame eines Personal-Rings trägt `groupChat.threadId` (die `19:`-ID des 1:1-Chats), und `ingest_incoming_progress` merkt sie sich als `conversation_id`. `LivePersonalCallTransport::answer_with_media` postete damit vor dem Klick `cp/conv.skype.com/conv/19%3A…/updateEndpointMetadata`. Eine `conv/…`-ID bei flightproxy ist die ID des **Call**s, nicht die des Chats; der Post scheitert, und `?` brach das Annehmen ab, bevor «Accept with audio» auf der Seite gedrückt wurde. Der Hub-Test-Double antwortete auf jeden Post mit 200 und zeichnete den Accept-Klick nicht auf, deshalb blieb der Fehler grün. Rot: `answering_a_personal_ring_presses_accept_on_the_page_when_flightproxy_refuses_the_chat_id` (Panic «Annehmen must press Accept on the Personal page»). Fix: Annehmen drückt nur noch den Accept der Seite; die Seite postet ihre Endpoint-Metadaten selbst auf der richtigen `conv`-ID.

Offen, nur live prüfbar: ob das Seiten-Label «Accept with audio» im laufenden `teams.live.com` stimmt und ob `run_page_script` die klingelnde Seite trifft. Derselbe Fehlertyp steckt in Ablehnen und Auflegen: beide posten `conv/19%3A…/leave` mit der Chat-ID, solange eine gemerkt ist. Nicht in diesem Ticket geändert.

2026-12-09 (zweiter Durchgang): Live-E2E mit `85717b20d` scheiterte weiter: Annehmen öffnete ein sichtbares Chromium, der Anrufer hörte weiter das Klingeln, Auflegen im **Hub** tat nichts, und der **Hub** zeigte «verbunden». Ursache: `HubController::answer_call_with_media` rief `finish_connected_call`, und weil Teams Personal keine **Hub**-`call_media()` hat, rief das `show_teams_client_call_window` (aus `2399133dd`, Spec `teams-session-without-a-window`, ADR-0015). Das startet die **Session** mit `TeamsLaunchMode::Visible` neu, beendet also die headless Seite, die den klingelnden **Call** hielt. Prozess-Beleg: die Personal-Chromium für `teams-personal-4` lief mit `--headless=new`, nach Annehmen lief ein neuer Prozess mit `--app=https://teams.live.com/v2/`. PipeWire zeigte die headless Chromium als Audioquelle am Headset, der Ton braucht also kein Fenster.

Entscheidung (vom Nutzer bestätigt, bewusste Änderung an ADR-0015): Für einen Teams-Personal-**Call** startet der **Hub** die Seite weder beim Verbinden sichtbar noch danach wieder headless neu. Ein Personal-Video-**Call** hat ohne Fenster kein Bild; das ist offen (siehe Spec).

Fix:
- `finish_connected_call` zeigt kein Teams-Fenster für ein Teams-Personal-**Account**.
- Der Provider setzt nach Annehmen Dialing statt Connected. `LivePersonalCallTransport` liest die Call-Controls der Seite im Hintergrund (`PageCallControls`: `Gone`, `Ringing`, `InCall`); nach gedrücktem Accept meldet `InCall` den **Call** als verbunden. `HubController::finish_answered_call` übernimmt Dialing, `follow_call_state` verbindet später.
- Der Live-Transport merkt sich die `groupChat.threadId` des Ring-Frames nicht mehr als `conv`-ID. Ablehnen und Auflegen eines eingehenden **Call**s drücken deshalb die Controls der Seite.

Rot vor dem Fix: `answering_a_personal_ring_keeps_the_call_on_the_windowless_page` (Panic: Annehmen startete die Personal-**Session** neu), `an_answered_personal_ring_shows_connected_only_once_the_page_is_in_the_call` (Kompilierfehler: die Seite konnte «im Call» nicht melden), `hanging_up_an_answered_personal_ring_presses_hang_up_on_the_page_that_holds_it` (Panic: Auflegen postete `conv/19%3A…/leave` statt Hang up zu drücken). Angepasst, weil sie den Fehler festschrieben: `answering_personal_page_progress_presses_accept_and_waits_for_the_page` (vorher «…connects_on_the_call_surface»), `answering_a_personal_ring_presses_accept_on_the_page_when_flightproxy_refuses_the_chat_id` (kein Verbunden direkt nach Annehmen), `rejecting_personal_page_progress_stops_the_ring` (Decline call statt `leave` mit Chat-ID).

Ausgehend: Ein ausgehender Live-Personal-**Call** lief bisher nicht in den Neustart, weil `LivePersonalCallTransport` nie `remote_connected` meldete; `finish_connected_call` lief für ihn nie, und der **Hub** blieb auf «klingelt». Der Schutz in `finish_connected_call` gilt auch für ihn. Ob ein ausgehender **Call** verbunden ist, sagen die Seiten-Controls nicht (Hang up steht schon beim Klingeln); das bleibt offen. Ebenso offen: Auflegen eines ausgehenden **Call**s postet weiter `conv/<Conversation-ID>/leave` laut Spec; ob flightproxy diese ID annimmt, ist live nicht gemessen.

Offen, nur live prüfbar: ob die Seite nach Accept wirklich Hang up ohne Accept zeigt, und ob Hang up / Decline call die Labels im laufenden `teams.live.com` sind.

2026-12-09 (Live-E2E mit `5de8a03a3`): Annehmen funktioniert, kein Neustart, Ton in beide Richtungen. Der **Hub** verlor den **Call** aber nach etwa 5 s («No connected Call», Verlauf «Incoming 0:05»), während der **Call** auf der Seite weiterlief. Capture der Button-`aria-label`s der Personal-Seite (nur Labels, ein Page-Target, keine iframes, alle 1.5 s):

| Zeit | Seite zeigt |
|------|-------------|
| 22:58:42 klingelt | «Accept with video», «Accept with audio», «Decline call» (dazu «Video call», «Audio call», «Unmuted», «Send») |
| 22:58:46 direkt nach Accept | nur «Calendar»: kein Accept, kein Decline, kein Hang up/Leave |
| 22:58:48 im **Call** | «Mute mic», «Turn camera on», «Leave» (dazu ein Profil-Label «… status In a call …») |
| 22:59:15 | wieder die Chat-Labels |

Es gibt keinen «Hang up»-Button; das Control im **Call** heisst «Leave». Beide Seiten-Scripts kennen «Leave» schon (Call-Controls-Read und Auflegen als Fallback). Ursache: die rund 2 s ohne Controls nach Accept las der Transport als `Gone`, und weil die Seite vorher geklingelt hatte, galt das als Ende. Fix: nach Accept beendet `Gone` den **Call** erst, wenn die Seite vorher `InCall` gezeigt hat oder wenn `Gone` länger als `ACCEPT_GAP_READS` (8) Seiten-Reads am Stück anhält. Die Grenze zählt Reads, keine Uhrzeit. Rot: `an_answered_personal_ring_survives_the_page_showing_no_controls_before_it_is_in_the_call` (Panic «the Hub dropped the Call while the page was still connecting»).

- 2026-12-09: Manueller Check bestanden (777b74221). Firefox mit einem zweiten Teams-Personal-Konto ruft das Personal-**Account** in xbabel an (Hyprland, PipeWire 1.6.12, Arctis-Headset). Annehmen im **Hub** verbindet ohne neues Fenster, beide Seiten hören sich, der **Hub** bleibt auf verbunden, und Auflegen im **Hub** beendet den **Call** auch in Firefox.
