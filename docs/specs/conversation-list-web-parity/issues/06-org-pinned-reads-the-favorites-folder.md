# 06: «Angeheftet» liest auch den Teams-Favoriten-Ordner

**What to build:** Das neue Teams legt Favoriten im Ordner «Favorites» der Conversation-Folders ab (CSA), nicht mehr in `properties.favorite`. Der Org-**Provider** meldet `conversation_pinned` auch für jede **Conversation** in diesem Ordner. Sonst blendet das Zeitfenster aus Ticket 04 einen alten Favoriten aus, den der Webclient zeigt (Live-Vergleich 2026-12-08: ein Direct vom 2026-05-10). Die Engine liest den Ordner schon (`chatsvc::Pins::pinned_chats`).

**Blocked by:** None (can start immediately)

**Touches:** `crates/xbabel-teams/src/org_chat/mod.rs`, `crates/xbabel-teams/src/org_chat/org_listing.rs`, `crates/xbabel-teams/src/org_chat/org_message_io.rs`

**Status:** done

- [x] **Provider** (`TeamsOrgLibraryChat`): Eine **Conversation** im Favoriten-Ordner meldet `conversation_pinned == true`, auch ohne `properties.favorite`.
- [x] **Hub** (`HubController::chat_list_rows`): Ein Favorit aus dem Ordner, 184 Tage vor der jüngsten Aktivität, bleibt gelistet.
- [x] Ein fehlgeschlagener Ordner-Abruf lässt die Liste stehen und gilt als «nicht angeheftet» (kein Fehler in der Liste).
- [x] Live: `./scripts/dev/teams-list-parity.sh` geht grün (vorher rot mit genau diesem Direct). Das Anzeige-Modell in `scripts/dev/teams_list_parity.py` kennt dafür den Favoriten-Ordner; der Org-Probe gibt ihn mit aus ([teams-live-probes](../../../agents/teams-live-probes.md)).
- [x] `./scripts/quality-gate.sh` und `./scripts/check-agent-guardrails.sh` grün.

## Comments

- 2026-12-08: `TeamsOrgLibraryChat::follow_favorites_folder` liest den CSA-Ordner «Favorites» (`chatsvc::Pins::pinned_chats`) über den Org-Seiten-Transport; `SessionPageTransport` schickt `/api/csa/` mit dem CSA-Scope. `attach_live_session` folgt dem Ordner, jede Aktualisierung von Seite 1 liest ihn neu. Angeheftet = `properties.favorite` oder im Ordner. Ein fehlgeschlagener erster Abruf gilt als «nicht angeheftet», ein fehlgeschlagener späterer behält den zuletzt gelesenen Ordner. Ohne `follow_favorites_folder` (Fake-Transport in den bestehenden Tests) geht keine Anfrage raus, die Skript-Reihenfolgen bleiben.
- Tests: Provider in `crates/xbabel-teams/tests/org_favorites_folder.rs` (Ordner pinnt, Fehlschlag, Refresh liest neu, Refresh-Fehlschlag behält, Live-Attach auf CSA-Scope; RED→GREEN, der Scope-Check per Mutation geprüft). Hub `a_favorite_from_the_teams_folder_stays_listed_184_days_before_the_newest_activity` in `controller/chats/tests/chat_list_window.rs` mit dem echten Org-Provider; rot, solange `list_flag` den Ordner ignoriert.
- `org_chat/mod.rs` ist eingefroren: Seite 1 laden/speichern, `refresh_first_page` und die Listen-Flags ziehen nach `org_chat/org_listing.rs` (1454 → 1341 Zeilen).
- Live 2026-12-08 (`./scripts/dev/teams-list-parity.sh`): `org: hub cache 134 | hub display 16 | web chats 16 | favorites folder 6` → GREEN. Dieselben Arbeitsdateien mit leerem Ordner: RED mit genau dem Direct vom 2026-05-10.
