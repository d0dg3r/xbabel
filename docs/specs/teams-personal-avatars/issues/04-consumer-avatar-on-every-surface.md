# 04: Consumer-Avatar auf allen Flächen

**What to build:** Überall, wo ein Consumer-**Participant** (`8:live:`) auftaucht, erscheint dasselbe **Avatar** wie auf seiner Chatzeile:
- als Absender in Group- und **Channel**-Streams (nie das **Logo** der Group oder des **Channel**s);
- auf der Kamera-aus-Kachel und dem Chip im **Call** Cockpit;
- in der ungelesenen Spalte von **Today**;
- in **People**, wenn der **Participant** zu einer **Person** aufgelöst wird und keine andere Fotoquelle eines hat.

Absender und **Call**-**Participant**s mit bekannter `8:live:`-MRI werden gegen den Teams-Personal-**Account** eingereiht, nach derselben Lieferregel wie in 02/03.

**Blocked by:** 02

**Touches:** `crates/xbabel-app/src/controller/avatars.rs`, `crates/xbabel-app/src/controller/today.rs`

**Status:** done

- [x] **Hub** (`HubController`): Ein Absender mit `8:live:`-MRI in einem Group- oder **Channel**-Stream wird bei verbundenem Teams-Personal-**Account** eingereiht, und die Auflösung der Absenderzeile liefert sein Foto und nicht das **Logo**.
- [x] **Hub** (`HubController`): Ein **Call**-**Participant** mit `8:live:`-MRI wird eingereiht, und Kachel und Chip im **Call** Cockpit lösen zum gespeicherten Foto auf.
- [x] **Hub** (`HubController`): Die ungelesene Zeile in **Today** für eine Consumer-Direct löst zum selben Pfad auf wie die Chatzeile.
- [x] **Hub** (`HubController`): Eine **Person**, deren E-Mail zu einer Consumer-Direct gehört, zeigt in **People** das gespeicherte **Participant**-Foto, wenn weder `Person.image` noch ein E-Mail-Avatar existiert.
- [x] Reicht eine dieser Flächen das aufgelöste Bild noch nicht an die gemeinsame Avatar-Komponente weiter, nennt dieses Kriterium die betroffene `ui_*.rs`-Datei. Es bleibt offen, bis ein Test belegt, dass die Fläche die Controller-Funktion aufruft.
- [x] `./scripts/quality-gate.sh` und `./scripts/check-agent-guardrails.sh` grün.

## Comments

- 2026-12-07 (Implementierung): `take_pending_avatar_fetches` reiht jetzt auch die Absender des offenen Streams ein (Group, **Channel**, Direct auf Teams Org oder Teams Personal), über dieselbe Lieferregel `participant_avatar_request`. Tests in `crates/xbabel-app/src/controller/tests/avatars_personal_surfaces.rs`, mit dem echten Personal-Provider aus `avatars_personal.rs` (die Fixture listet Dirks Direct jetzt ungelesen und mit E-Mail):
  - Box 1: `hub_queues_consumer_stream_sender_against_personal_account_and_shows_his_photo_not_the_logo` (RED vor dem Fix: nichts eingereiht; **Channel**-Kopf bleibt beim **Logo**, Absenderzeile in **Channel** und Group zeigt Dirks Foto).
  - Box 2: `hub_queues_consumer_call_participant_and_shows_his_photo_on_tile_and_chip` (Org-**Call**, Bot `28:` nie eingereiht). Seit 03 schon grün; Mutationen (Call-Einreihung aus, Chip-Auflösung aus) machen ihn rot.
  - Box 3: `hub_shows_the_chat_row_photo_of_a_consumer_direct_on_its_today_unread_row`. Schon grün; Mutation in `today.rs` (`image: None`) macht ihn rot. `today.rs` brauchte keine Änderung.
  - Box 4: `hub_shows_the_stored_participant_photo_for_a_person_of_a_consumer_direct_on_people` (Graph antwortet `Ok(None)` für die E-Mail, Liste und Sheet zeigen das **Participant**-Foto). Schon grün; Mutation im Direct-Rückfall von `resolve_person_avatar` macht ihn rot.
  - Box 5: Keine Fläche fehlte. `every_consumer_avatar_surface_hands_the_hub_image_to_the_shared_avatar_component` belegt für `ui_calendar/chat_thread.rs`, `ui_call_cockpit/media.rs`, `ui_call_cockpit/widgets.rs`, `ui_calendar/today.rs` und `ui_people.rs`, dass jede Fläche die Controller-Funktion aufruft und ihr Bild an `obsidian_avatar` gibt (Mutation in `chat_thread.rs` macht ihn rot).
