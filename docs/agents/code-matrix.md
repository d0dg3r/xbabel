# Code-Matrix

Wohin ein Verhalten gehört. Zeilenzahlen stehen nicht hier. Eingefroren heisst: der Pfad steht in [`scripts/guard-allowlists/rust-file-ceilings.txt`](../../scripts/guard-allowlists/rust-file-ceilings.txt). Das Gesetz dazu ist [`file-shape.md`](file-shape.md).

So suchst du:

1. Begriff aus [`GLOSSARY.md`](../../GLOSSARY.md) nehmen (Conversation, Channel, Call, Person, Account, …).
2. Die Zeile unten öffnen, nur diese Datei lesen.
3. Ist die Datei eingefroren, das genannte Geschwister anlegen oder erweitern. Die Methode bleibt auf `HubController`, `XbabelHubView` oder dem Provider-Trait.

Geschwister, die es noch nicht gibt, sind der Ort für den nächsten Change. Sie sind keine zweite öffentliche Oberfläche.

## Hub-Kern

| Verhalten | Datei | Geschwister, sobald eingefroren |
| --- | --- | --- |
| `HubController`-Typ, Boot, Sektion, Kontext | [`controller/mod.rs`](../../crates/xbabel-app/src/controller/mod.rs) | Hub-weite Tests nach [`controller/tests/`](../../crates/xbabel-app/src/controller/tests/): `boot`, `calendar`, `chats`, `calls`, `today`, `people`, `stage`, `slack`, `matrix`, `talk`, `plugin`, `palette`, `settings`, `hub` |
| Conversation-Liste, Triage, Zeilen, Kanäle | [`controller/chats/chat_list.rs`](../../crates/xbabel-app/src/controller/chats/chat_list.rs) | Typen bleiben in [`chats/mod.rs`](../../crates/xbabel-app/src/controller/chats/mod.rs) |
| Archiv-Walk im Hintergrund, Recheck, «Weitere laden…» (ADR-0033) | [`controller/chats/archive_walk.rs`](../../crates/xbabel-app/src/controller/chats/archive_walk.rs) | Inbox-Refresh (Seite 1): `controller/chats/open_conversation.rs` (`refresh_inbox`). Walk und Seite-1-Refresh schliessen sich pro Account aus |
| Sichtbarkeit einer Conversation (Webclient-Parität, ADR-0033) | [`controller/chats/chat_list.rs`](../../crates/xbabel-app/src/controller/chats/chat_list.rs) (`visible_conversations`, `conversation_in_web_window`) | Provider-Seite: `org_chat/org_message_io.rs` (`conversation_row_is_hidden`, `summary_from_conversation`), `org_chat/org_listing.rs` (angeheftet = `properties.favorite` oder Teams-Favoriten-Ordner), `personal_chat/personal_message.rs` (`hidden_in_teams`). Live gegen den Webclient: [`teams-live-probes.md`](teams-live-probes.md) |
| Provider anbinden, Session-Specs, Health | [`controller/chats/chat_providers.rs`](../../crates/xbabel-app/src/controller/chats/chat_providers.rs) | — |
| Tray, Hotkeys, Presence-Wahl (im Hintergrund veröffentlicht, Antworten nimmt der Tick: `take_presence_choice_answers`), Fenster sichtbar | [`controller/chats/hub_tray.rs`](../../crates/xbabel-app/src/controller/chats/hub_tray.rs) | Plattform bleibt `linux_tray.rs` / `linux_hotkeys.rs`. Tests der Wahl im Hintergrund in `chats/tests/presence_choice_background.rs` |
| Verzeichnis-Suche und Dropdown | [`controller/chats/directory.rs`](../../crates/xbabel-app/src/controller/chats/directory.rs) | — |
| Offene Conversation, Composer, Inspector, Inbox | [`controller/chats/open_conversation.rs`](../../crates/xbabel-app/src/controller/chats/open_conversation.rs) | Senden: [`open_send.rs`](../../crates/xbabel-app/src/controller/chats/open_send.rs) |
| Realtime, Tippen, Reaktionen, Bearbeiten, geplant | [`controller/chats/conversation_actions.rs`](../../crates/xbabel-app/src/controller/chats/conversation_actions.rs) | — |
| Anruf aus der offenen Conversation vorbereiten | [`controller/chats/call_from_chat.rs`](../../crates/xbabel-app/src/controller/chats/call_from_chat.rs) | Platzieren bleibt `call.rs` |
| Call-Ereignisse vom Provider, Stumm, Kamera, Teilen, Bühnenbild | [`controller/chats/call_media.rs`](../../crates/xbabel-app/src/controller/chats/call_media.rs) | Welcher Ton dazu spielt: `controller/call_sounds.rs` |
| Klingeln hörbar: **Ringtone** und **CallTone** (Freiton, Besetztton, Auflegeton), welcher Ton auf welchem Lautsprecher (ADR-0035) | [`controller/call_sounds.rs`](../../crates/xbabel-app/src/controller/call_sounds.rs) | Tests in `controller/call_sounds/tests.rs`, Besetzt- und Auflegeton in `call_sounds/tests/end_tones.rs` |
| **Transcript** eines nativen **Call** (ADR-0036): Cockpit-Steuerung, Mitschnitt, Sprachlauf nach dem **Call** im Hintergrund, 4-Stunden-Grenze, «Jetzt schreiben», **Transcript**s an der **Conversation** | [`controller/call_transcript.rs`](../../crates/xbabel-app/src/controller/call_transcript.rs) | **TranscriptConsent** für «Ganzer Call» (Anfrage, Antworten, «mündlich», Neue im **Call**, Startfreigabe der Gegenseite): `controller/call_transcript/consent.rs`, Tests in `consent/tests.rs` (1:1) und `consent/meeting_tests.rs` (Jitsi). «Transkript bereit»: `call_transcript/ready.rs`. Tests in `call_transcript/tests.rs`, Fixture `call_transcript/fixture.rs` |
| Settings «Transkription» (ADR-0036): Felder, Modelldateien, Rechenkerne und Sprache, Startmodus und Anfrage, Aufbewahren, Pro **Account** | [`controller/settings_transcript.rs`](../../crates/xbabel-app/src/controller/settings_transcript.rs) | Modelldateien (Download, Ordner, Hinweis): `settings_transcript/model_files.rs`. Lauf: `run_settings.rs`. Startmodus, Rückfall, Anfragesprache, «Transkript schreiben»: `call_settings.rs`. Aufbewahren und Speicher: `retention.rs`. Pro **Account**: `accounts.rs`. Feldliste: `fields.rs`. Tests je im gleichnamigen Ordner |
| Call platzieren, annehmen, ablehnen, auflegen | [`controller/call.rs`](../../crates/xbabel-app/src/controller/call.rs) | Tests nach `controller/call/tests.rs`. Produktion bleibt diese Datei |
| Cockpit-Layout | [`controller/call_cockpit.rs`](../../crates/xbabel-app/src/controller/call_cockpit.rs) | Tests nach `controller/call_cockpit/tests.rs` |
| Gespeicherte Hub-Call-Geräte | [`controller/hub_call_devices.rs`](../../crates/xbabel-app/src/controller/hub_call_devices.rs) | Tests in `controller/hub_call_devices_tests/` |
| Anrufhistorie | [`controller/call_history.rs`](../../crates/xbabel-app/src/controller/call_history.rs) | unter 1200. Vor dem Anhängen `wc -l` |
| Wählen | [`controller/dial.rs`](../../crates/xbabel-app/src/controller/dial.rs) | — |
| Today | [`controller/today.rs`](../../crates/xbabel-app/src/controller/today.rs) | Tests in `controller/today_tests/`. Produktion bleibt diese Datei |
| Kalender im Hub | [`controller/calendar.rs`](../../crates/xbabel-app/src/controller/calendar.rs) | unter 1200. Vor dem Anhängen `wc -l` |
| Kalender-Katalog | [`controller/catalog_calendar.rs`](../../crates/xbabel-app/src/controller/catalog_calendar.rs) | das angefasste Katalogstück nach `controller/catalog_calendar/<area>.rs` |
| Termin-Inspector: **CalendarSource** des gewählten **UnifiedEvent**, Nur-lesen-Badge, RSVP-Segmente | [`controller/catalog_calendar/inspector.rs`](../../crates/xbabel-app/src/controller/catalog_calendar/inspector.rs) | Shell: `ui_calendar/inspector.rs`. Shell-Tests in `controller/tests/calendar_shell.rs` |
| Agenda: **UnifiedEvent**s nach lokalem Tag mit Datumsüberschrift | [`controller/catalog_calendar/agenda.rs`](../../crates/xbabel-app/src/controller/catalog_calendar/agenda.rs) | Shell: `ui_calendar/grids.rs`. Shell-Tests in `controller/tests/calendar_shell.rs` |
| Rechte Kalenderspalte (Inspector oder Editor), Mini-Monat, Ziel-**CalendarSource**, Rolle von «+ Neuer Termin» | [`controller/catalog_calendar/editor.rs`](../../crates/xbabel-app/src/controller/catalog_calendar/editor.rs) | Shell: `ui_calendar/editor.rs`, `ui_calendar/inspector.rs`, `ui_calendar/center.rs`. Shell-Tests in `controller/tests/calendar_shell.rs` |
| Onboarding-Katalog | [`controller/catalog.rs`](../../crates/xbabel-app/src/controller/catalog.rs) | das angefasste Stück nach `controller/catalog/<provider>.rs`. Sätze der offenen **Conversation** (eigener Absender, Lesebestätigung, leere Ansicht, Kopfzeilen-Tooltips): `controller/catalog/conversation_view.rs`. Sätze des Abschnitts **Calls**: `controller/catalog/calls.rs` |
| Person, Personenblatt, Neuer Chat | [`controller/people.rs`](../../crates/xbabel-app/src/controller/people.rs) | Kindmodule unter `controller/people/`: Neuer-Chat-Karte (öffnen, schliessen, Feld, Treffer, Pfad wählen) `neuer_chat_card.rs`, **Person**-Detail (Aktionen, Mail-/Telefonzeilen, Quellen) `person_detail_view.rs`, `UserPlus` in **Personen** (Formular oder Adressbuch-Hinweis) `personen_new_entry.rs`. Listenkopf und leere Zustände: `controller/people_list_view.rs`. Tests in `controller/people_tests/` |
| Adressbuch-Quelle | [`controller/address_book.rs`](../../crates/xbabel-app/src/controller/address_book.rs) | unter 1200. Vor dem Anhängen `wc -l` |
| Suche | [`controller/search.rs`](../../crates/xbabel-app/src/controller/search.rs) | unter 1200. Vor dem Anhängen `wc -l` |
| Entwürfe | [`controller/drafts.rs`](../../crates/xbabel-app/src/controller/drafts.rs) | unter 1200. Vor dem Anhängen `wc -l` |
| **Drafts**-Listenkopf und leerer Zustand | [`controller/drafts_view.rs`](../../crates/xbabel-app/src/controller/drafts_view.rs) | Shell: `ui_drafts.rs` |
| Settings-Fläche | [`controller/settings.rs`](../../crates/xbabel-app/src/controller/settings.rs) | unter 1200. Vor dem Anhängen `wc -l` |
| Settings-Bereiche | [`controller/settings_areas.rs`](../../crates/xbabel-app/src/controller/settings_areas.rs) | unter 1200. Vor dem Anhängen `wc -l` |
| Konto-Liste und Konto-Commit | [`controller/settings_accounts.rs`](../../crates/xbabel-app/src/controller/settings_accounts.rs) | Tests in `controller/settings_accounts_tests/`. Das angefasste Stück zieht in ein Kindmodul unter `controller/settings_accounts/`: Erneut anmelden (Angebot, Formular, Commit, Google-Grant) `reauthentication.rs`, Tests in `settings_accounts_tests/reauth.rs`. Fähigkeiten-Chips der **Account**-Karte und der **Provider**-Kachel `capabilities.rs`. Fehlersatz der **Account**-Karte (roher Text nur ins Log) `error_sentence.rs`. Identitätszeile der **Account**-Karte (nie die rohe **Account**-Id) `identity_line.rs`. Tests je im gleichnamigen File unter `settings_accounts_tests/` |
| Statusfehler über Chats, Calls und dem **Call**-Cockpit: ein Satz pro Fehlerart, Herkunft (**Account**) des Fehlers, roher Text einmal pro Änderung ins Log | [`controller/chats/status_error.rs`](../../crates/xbabel-app/src/controller/chats/status_error.rs) | Sätze: `controller/interface_language/copy_status_error.rs`. Tests in `controller/tests/status_error.rs`, Shell-Test in `controller/tests/status_error_shell.rs` |
| Abgelaufene Google-**Session**: Ablehnung des Grants festhalten (Zeit der ersten Ablehnung), angezeigte Zeile eines Sync-Fehlers, Sync-Status eines Kontos | [`controller/google_session.rs`](../../crates/xbabel-app/src/controller/google_session.rs) | Tests in `controller/google_session_tests.rs`. Ob Google den Grant ablehnt, entscheidet der Provider (`xbabel_calendar::google::is_refused_google_grant`) |
| Ein Sync des Hub: Kalender- und Mail-Fetch laufen nebeneinander im Hintergrund, der Hub übernimmt jedes Ergebnis beim Eintreffen; «Jetzt synchronisieren» startet nichts, solange eine Hälfte läuft | [`controller/hub_sync.rs`](../../crates/xbabel-app/src/controller/hub_sync.rs) | Tests in `controller/tests/hub_sync.rs`. Fetch und Ingest der Mail stellt `xbabel-mail` `sync.rs` (`fetch_person_mail`, `ingest_person_mail`); die Hintergrund-Fetches startet `ui_settings/mod.rs` (`trigger_sync`) |
| Settings-Katalog, Studio, Sync | `controller/settings_catalog.rs`, `settings_studio.rs`, `settings_sync.rs` | — |
| Satzkatalog InterfaceLanguage | [`controller/interface_language/`](../../crates/xbabel-app/src/controller/interface_language/) | `copy_google.rs`, `copy_chat_accounts.rs`, `copy_calendar.rs`, `copy_teams.rs`, `copy_hub.rs`, `copy_jitsi.rs` (native Jitsi **Call**), `copy_transcript.rs` (**Transcript** eines **Call**), `copy_status_error.rs` (Statusfehler über Chats, Calls und Cockpit). Methodenname bleibt der Schlüssel |
| Teams-Session, Start, Graph | [`controller/session_lifecycle.rs`](../../crates/xbabel-app/src/controller/session_lifecycle.rs) | Tests in `controller/session_lifecycle_tests/`. Produktion bleibt diese Datei |
| Graph-Zugriffstoken der Teams-**Session** im Hintergrund lesen, nur geänderte Tokens in den Schlüsselbund | [`controller/teams_graph_tokens.rs`](../../crates/xbabel-app/src/controller/teams_graph_tokens.rs) | Tests in `controller/tests/teams_graph_tokens.rs`, gemeinsame Fixture `controller/tests/teams_session_page.rs`. Den Seitenleser stellt `xbabel-teams` `session.rs` (`TeamsSessionPageReader`). Ob jemand den Schlüssel seither schrieb, zählt `controller/secret_presence.rs` (`writes_to`) |
| Token-Erneuerung nach einem Outlook-Fehler: Graph-Zugriffstoken des **Account** im Hintergrund lesen, danach dessen Outlook-Kalender erneut im Hintergrund abrufen | [`controller/outlook_token_renewal.rs`](../../crates/xbabel-app/src/controller/outlook_token_renewal.rs) | Tests in `controller/tests/outlook_token_renewal.rs`. Den Lesevorgang übernimmt der Tick in `controller/teams_graph_tokens.rs` (`take_teams_graph_tokens`); den erneuten Abruf startet `ui_settings/mod.rs` (`start_calendar_refetch`) |
| Die 15-Sekunden-Runde der Teams-**Session** (`poll_teams_sessions`): beendete Prozesse, Zustand und Fenster aus der fertigen Hintergrundprüfung, dann neue Prüfung und Token-Lesen im Hintergrund | [`controller/teams_session_health.rs`](../../crates/xbabel-app/src/controller/teams_session_health.rs) | Tests in `controller/tests/teams_session_health.rs`, gemeinsame Fixture `controller/tests/teams_session_page.rs` (startet wie `open_hub`). Die Prüfung läuft über `TeamsSessionPageReader` in `xbabel-teams` `session.rs`; die Fensterregeln bleiben in `session_lifecycle.rs` (`apply_teams_probe_status`) |
| HubBackup | [`controller/hub_backup.rs`](../../crates/xbabel-app/src/controller/hub_backup.rs) | Tests in `controller/hub_backup_tests/` |
| Benannte Bildschirmzustände für den Screenshot-Lauf (`XBABEL_SCREEN`, nichts wird gespeichert) | [`controller/screen_state.rs`](../../crates/xbabel-app/src/controller/screen_state.rs) | Shell-Test in `controller/tests/screen_state_shell.rs` |
| Rahmen, Stream, Palette, Stage, Startup | `frame.rs`, `stream.rs`, `palette.rs`, `stage.rs`, `startup.rs` | — |
| Sichtbare Sätze ausserhalb des Katalogs | [`controller/connect_copy.rs`](../../crates/xbabel-app/src/controller/connect_copy.rs) | — |

## Hub-Shell

| Verhalten | Datei | Geschwister, sobald eingefroren |
| --- | --- | --- |
| Fenster, Rail, Topbar | [`main.rs`](../../crates/xbabel-app/src/main.rs) | Hyprland/X11/Tray-Klicks: [`shell_window.rs`](../../crates/xbabel-app/src/shell_window.rs) |
| Sekunden-Tick (Hintergrund-Refresh, Tray-/Hotkey-Eingaben, Repaint) | [`hub_tick.rs`](../../crates/xbabel-app/src/hub_tick.rs) | — |
| Check, MCP, Prozessstart | [`process_cmd.rs`](../../crates/xbabel-app/src/process_cmd.rs) | — |
| Chat-Liste und Chat-Verlauf | [`ui_calendar/chat_list_column.rs`](../../crates/xbabel-app/src/ui_calendar/chat_list_column.rs), [`ui_calendar/chat_thread.rs`](../../crates/xbabel-app/src/ui_calendar/chat_thread.rs) | Suche und Inspector: `ui_calendar/chats.rs`; welche Zeile im Verlauf steht (gelöscht, bearbeitet), auch im **Call**-Chat: [`ui_calendar/transcript.rs`](../../crates/xbabel-app/src/ui_calendar/transcript.rs) |
| **Transcript**s an der **Conversation**: Sprachlauf, «Jetzt schreiben» mit Hinweis, Karten mit Kopieren und Löschen | [`ui_calendar/call_transcripts.rs`](../../crates/xbabel-app/src/ui_calendar/call_transcripts.rs) | Cockpit-Steuerung und Zustimmungsleiste: `ui_call_cockpit/dial.rs`. Settings «Transkription»: `ui_settings/pages.rs` |
| Calls-Seite | [`ui_calendar/calls.rs`](../../crates/xbabel-app/src/ui_calendar/calls.rs) | — |
| Today-Seite | [`ui_calendar/today.rs`](../../crates/xbabel-app/src/ui_calendar/today.rs), [`ui_calendar/today_slot.rs`](../../crates/xbabel-app/src/ui_calendar/today_slot.rs) | — |
| Kalendergitter | [`ui_calendar/grids.rs`](../../crates/xbabel-app/src/ui_calendar/grids.rs), [`ui_calendar/week.rs`](../../crates/xbabel-app/src/ui_calendar/week.rs) | `render_center` bleibt in `ui_calendar/center.rs` |
| Termin-Inspector (rechte Kalenderspalte, Termindetail auf **Today**) | [`ui_calendar/inspector.rs`](../../crates/xbabel-app/src/ui_calendar/inspector.rs) | Kopfzeile und Ansichtsumschalter bleiben in `ui_calendar/center.rs` |
| **HubBackup** auf **Settings**: Felder, Liste, Speichern, Importieren, Ersetzen bestätigen | [`ui_settings/backup.rs`](../../crates/xbabel-app/src/ui_settings/backup.rs) | Hub-Seite: `controller/hub_backup.rs`. Shell-Tests in `controller/tests/settings_shell.rs` |
| Settings-Konten | [`ui_settings/accounts.rs`](../../crates/xbabel-app/src/ui_settings/accounts.rs) | Seitenrahmen: `ui_settings/studio.rs`. Onboarding-Formular: `ui_settings/studio_cards.rs` |
| Google-Browser-Anmeldung (Loopback, PKCE, Token-Tausch), gemeinsam für Verbinden und «Erneut anmelden» | [`ui_settings/google_sign_in.rs`](../../crates/xbabel-app/src/ui_settings/google_sign_in.rs) | Speichern des Grants bleibt im Hub: `controller/settings_accounts/reauthentication.rs` |
| Call-Cockpit | [`ui_call_cockpit/dial.rs`](../../crates/xbabel-app/src/ui_call_cockpit/dial.rs) | Medienbühne: `ui_call_cockpit/media.rs`. Widgets: `ui_call_cockpit/widgets.rs` |
| Personen, Entwürfe, Palette, Stage | `ui_people.rs`, `ui_drafts.rs`, `ui_palette.rs`, `ui_stage.rs` | — |
| Fläche, Tokens, Schrift, Chrome | [`surface/mod.rs`](../../crates/xbabel-app/src/surface/mod.rs) | Tokens: `surface/chrome.rs`, `calendar.rs`, `conversation.rs`, `today.rs`, `drafts.rs`, `settings.rs`, `calls.rs` |
| Tray, Hotkeys, D-Bus | `linux_tray.rs`, `linux_hotkeys.rs`, `linux_dbus.rs` | Plattform, nicht die Hub-Entscheidung. Tray-Zustand im Hub liegt bei `hub_tray` |
| Gerätequelle des Rechners, Call-Bilder, Hub-Töne abspielen | `computer_call_devices.rs`, `call_pictures.rs` | `computer_call_devices.rs` spielt auch die vom **Hub** gerechneten Töne (**Ringtone**, **CallTone**) über `pw-cat` auf dem gewählten Lautsprecher |

Ein UI-Change, der eine Element-Id oder den Baum ändert, ist kein reiner Schnitt. Der Schnitt verschiebt ganze `render_*`-Funktionen und behält die Ids.

## Provider und Kern

| Verhalten | Datei | Geschwister, sobald eingefroren |
| --- | --- | --- |
| Domain-Typen | [`xbabel-core/src/domain.rs`](../../crates/xbabel-core/src/domain.rs) | keiner. Katalog, von der Decke ausgenommen |
| Provider-Traits | [`xbabel-core/src/contracts.rs`](../../crates/xbabel-core/src/contracts.rs) | — |
| Diagnose-Log | [`xbabel-core/src/diagnostics.rs`](../../crates/xbabel-core/src/diagnostics.rs) | Tests in `diagnostics/tests.rs`. Das angefasste Stück nach `diagnostics/<topic>.rs` |
| SQLite-Cache | [`xbabel-store/src/sqlite.rs`](../../crates/xbabel-store/src/sqlite.rs) | unter 1200. Vor dem Anhängen `wc -l` |
| **UnifiedEvent**-Tabelle, Titelsuche (`events_fts` am `search_key`), Migration alter Stores | [`xbabel-store/src/sqlite_event_search.rs`](../../crates/xbabel-store/src/sqlite_event_search.rs) | Tests in `xbabel-store/tests/event_search_index.rs`. Schreiben und Löschen eines Events bleiben in `sqlite.rs` (`upsert_event_on`, `delete_event_on`) |
| Teams Org ChatProvider | [`xbabel-teams/src/org_chat/mod.rs`](../../crates/xbabel-teams/src/org_chat/mod.rs) | Mapping: `org_message.rs` und `org_message_io.rs`. Seite 1 (Inbox-Refresh im Hintergrund), Archiv-Walk über `backwardLink` im Hintergrund, Listen-Flags und Favoriten-Ordner: `org_listing.rs`. Directory-Transport: `org_directory.rs` |
| Teams Org CallProvider | [`xbabel-teams/src/org_call.rs`](../../crates/xbabel-teams/src/org_call.rs) | Live-Adapter und Fake bleiben zwei Typen. Der angefasste Adapter zieht in `org_call_live.rs` oder `org_call_fake.rs` |
| Teams Org: wie ein **Call** endete (Engine-Endgrund → `CallEndKind`) | [`xbabel-teams/src/org_call/call_end.rs`](../../crates/xbabel-teams/src/org_call/call_end.rs) | Tests in `xbabel-teams/tests/org_call_tone_signals.rs` |
| Teams Personal Chat | [`xbabel-teams/src/personal_chat.rs`](../../crates/xbabel-teams/src/personal_chat.rs) | Kurzprofile (Titel, E-Mail, **Avatar** eines Consumer-**Participant**): Kindmodul `personal_chat/profiles.rs`. CSA-Zeilen → **Conversation**-Summary (inkl. Weglassen versteckter/leerer Chats): Kindmodul `personal_chat/personal_message.rs` |
| Teams Personal Call, Session, Presence | `personal_call.rs`, `session.rs`, `org_presence.rs`, `org_realtime.rs` | — |
| Org-Call-Tests, Paging-Tests, Personal-List-Tests | `xbabel-teams/tests/org_call.rs`, `org_conversation_paging.rs`, `personal_list_and_gate.rs` | der nächste Test in eine neue Datei mit dem engeren Verhalten, nicht ans Ende |
| Lokales Whisper für **Transcript**s (ADR-0036): Modelle, Modellregal, Download, Rechner, Sprachlauf | [`xbabel-transcribe/src/lib.rs`](../../crates/xbabel-transcribe/src/lib.rs) | `model.rs`, `shelf.rs`, `download.rs`, `computer.rs`, `transcriber.rs` (Trait), `whisper.rs` (whisper.cpp). Den Mitschnitt im Engine stellt `xbabel-teams` `transcript_tap.rs` |
| Kalender, Mail, Slack, Matrix, Talk, SIP, Babelfish | je `src/` der Crate | eine Crate, ein Provider. Eine Datei über 900 Zeilen vor dem Anhängen messen |

`vendor/teams-engine`, `imap-proto` und `libwebrtc` stehen nicht in dieser Matrix. Änderungen dort folgen dem Vendor-Schnitt, nicht diesem Geschwister-Namen.
