# Teams-Live-Proben

Lesende Proben gegen die laufenden Teams-Sessions einer gestarteten xbabel-Instanz. Nimm sie, wenn ein Test grün ist, die App aber etwas anderes zeigt als der Teams-Webclient.

## Conversation-Liste gegen den Webclient (ADR-0033)

```bash
./scripts/dev/teams-list-parity.sh            # Exit 0 grün, 1 rot, 2 keine Session
PARITY_DIR=/pfad ./scripts/dev/teams-list-parity.sh   # Arbeitsdateien behalten
```

Das Skript vergleicht die **Anzeige** des Hubs mit den Chats, die der Webclient rendert, nicht den Cache. Die Anzeige rechnet [`scripts/dev/teams_list_parity.py`](../../scripts/dev/teams_list_parity.py) nach: Cache minus in Teams versteckte Zeilen minus das 183-Tage-Fenster. Angeheftet (vom Fenster ausgenommen) ist eine Zeile mit `properties.favorite` oder im Teams-Favoriten-Ordner; den Ordner schreibt der Org-Probe nach `org_favorites.txt`. Ändert sich `conversation_row_is_hidden`, `hidden_in_teams`, `conversation_in_web_window` oder das Org-Flag «angeheftet» (`org_listing.rs`), zieht das Modell im selben Commit mit.

Bekannte Grenzen:

- Personal hat keinen lesbaren Web-Baum. Dort prüft das Skript nur, ob der Cache Zeilen hält, die CSA versteckt, leer oder gar nicht mehr meldet.
- «web ids chatsvc does not list» zählt Einträge im Web-Baum, die chatsvc nie liefert. Kein Rot: Am 2026-12-08 antworteten alle fünf solchen Chats bei `ChatListing::conversation` (chatsvc) und `aggregator_chat` (CSA) mit 404 «Conversation was not found»; der Webclient zeigt sie nur noch aus seinem lokalen Zwischenspeicher. Der sechste Eintrag war eine Viva-Engage-Community (`@EngageCommunity`), kein Teams-Chat. Steigt die Zahl, frag diese Ids zuerst einzeln ab, bevor du einen Hub-Fehler vermutest.

## Regeln für eigene Proben

- Port und Slot per `pgrep -af "user-data-dir=.*/teams-org-[0-9]+ .*remote-debugging-port"` finden. Der Slot ist das Ende der Account-Id (`teams:org:<slot>`).
- Rohzeilen holen die Examples `conversation_rows_probe` und `personal_conversation_rows_probe` in `vendor/teams-engine/crates/chatsvc/examples/` (`CDP_ENDPOINT`, `DUMP_PATH`). Mit `FAVORITES_PATH` schreibt der Org-Probe zusätzlich die Ids im Favoriten-Ordner, eine pro Zeile.
- Personal braucht `Session::connect_with(endpoint, SessionConfig::for_personal())`. `Session::connect` panict beim ersten Seitenabruf mit «no entry found for key».
- Nur lesen: kein Senden, kein Klick, kein Ausblenden. Ein Scroll im Web-Baum stellt die Position am Ende wieder her.
- Tokens, Cookies und Header nie in Dateien schreiben oder ausgeben (Zero-token-Regel, ADR-0004/ADR-0018). Arbeitsdateien enthalten Chat-Ids und Vorschauen und gehören in ein Temp-Verzeichnis, nicht ins Repo.
- `hub.sqlite` nur mit `sqlite3 -readonly` öffnen.

Für einen offenen Live-Testanruf (Aufbau, Checkliste, Befunde): [live-call-test.md](live-call-test.md).
