# 07: Ein versteckter Personal-Chat kommt mit einer ungelesenen Nachricht zurück

**What to build:** Bug vom 2026-12-10. Joe schreibt vom Telefon als Teams-Org-Benutzer an das Teams-Personal-**Account** (`teams:personal:4`). Teams spielt den Hinweiston, der Webclient zeigt den Direct-Chat mit der neuen Vorschau, der **Hub** zeigt ihn nie. Ursache: Die CSA-Zeile trägt weiter `hidden: true` (der Chat war früher einmal ausgeblendet), aber `isRead: false`. Der Webclient zeigt eine versteckte Zeile wieder, solange sie eine ungelesene Nachricht hält; `hidden_in_teams` (Ticket 02) ließ sie immer weg. Neu: `hidden: true` versteckt nur, solange die Zeile nicht `isRead: false` trägt. Eine gelesene versteckte Zeile (im Live-Fang zusätzlich `relationshipState.inQuarantine: true`) bleibt weg (ADR-0033, Nachtrag 2026-12-10).

**Blocked by:** None (can start immediately)

**Touches:** `crates/xbabel-teams/src/personal_chat/personal_message.rs`, `scripts/dev/teams_list_parity.py`

**Status:** done

- [x] **Provider** (Personal-Liste, `list_personal_conversations`): Ein versteckter Direct mit `isRead: false` erscheint; ein versteckter, gelesener Direct in Quarantäne bleibt weg.
- [x] `./scripts/quality-gate.sh` und `./scripts/check-agent-guardrails.sh` grün.
- [x] **Manual:** Nach Neustart der App schreibt eine Person mit einem neuen Token vom Org-Telefon an das Personal-**Account**; der Direct erscheint im **Hub** mit der Vorschau innerhalb einer Poll-Runde (8 s). Ergebnis unter `## Comments`.

## Comments

- 2026-12-10 Diagnose: hub.sqlite hielt für `teams:personal:4` den Chat `19:uni01_fgyms…` nie. Der Hub speichert den Provider-Schnappschuss 1:1 (`replace_account_conversations`, nach Id, ohne Zusammenführen), Personal hat keinen Push und pollt CSA alle 8 Ticks, das 183-Tage-Fenster wirkt nur auf die Anzeige. Damit blieb nur der CSA-Filter. Live-Fang (lesend, `personal_conversation_rows_probe`, 14 Zeilen): `fgyms` mit `hidden: true`, `isEmptyConversation: false`, `isRead: false`, `isLastMessageFromMe: false`, `inQuarantine: false`, beide Mitglieder `8:live`, letzte Nachricht = Diagnose-Token. Vergleichszeile `rxrqal5…`: `hidden: true`, `isRead: true`, `isLastMessageFromMe: true`, `inQuarantine: true`, im Webclient nicht sichtbar. `48:notes` liefert CSA gar nicht (eigenes Thema, hier nicht behandelt).
- Provider-Test `personal_list_shows_a_hidden_direct_again_once_an_unread_message_arrives` in `crates/xbabel-teams/tests/personal_list_visibility.rs` mit beiden Live-Formen: RED (`left: []`), nach dem Fix GREEN. Gegenproben per Mutation: Bedingung auf `true` (alter Stand) → rot; versteckte Zeilen immer zeigen → rot (die Quarantäne-Zeile taucht auf).
- Regel bewusst eng: nur `isRead: false`. `isLastMessageFromMe` und `inQuarantine` trennen die beiden Live-Zeilen nicht zusätzlich und bleiben ungenutzt, bis eine Zeile sie braucht. Das Live-Paritätsmodell `scripts/dev/teams_list_parity.py` zieht dieselbe Regel nach.

- 2026-12-10: Manueller Check bestanden (56aea774d). Nach Neustart schickt joe@example.net vom Telefon das Token `xbdiag2` an das Personal-**Account**; der Hub-Store hat es im Personal-Direct «Jo Example», und die Person sieht den Chat mit der Nachricht im **Hub**. Vorher (`xbdiag1`) fehlte der Chat im Store ganz.
- 2026-12-10 (abends): Die Regel dieses Tickets («`hidden: true` versteckt, solange nicht `isRead: false`») ist durch [Ticket 08](08-personal-list-follows-teams-web-hidden.md) ersetzt. Live listet eine frisch geladene Teams-Webseite beide versteckten Zeilen, auch die gelesene in Quarantäne; mit dieser Regel verschwand der 1:1 des Nutzers etwa 5 s nach dem Lesen aus dem **Hub**. Der Test `personal_list_shows_a_hidden_direct_again_once_an_unread_message_arrives` heißt jetzt `personal_list_keeps_read_hidden_directs_as_the_teams_web_client_does` und erwartet beide Zeilen; `scripts/dev/teams_list_parity.py` folgt der neuen Regel.
