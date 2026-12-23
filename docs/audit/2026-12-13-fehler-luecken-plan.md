# xbabel Audit 2026-12-13: Fehler, Lücken und Plan

> **Stand:** 2026-12-13 auf `main` (f5e97936). Statisches Review des Workspaces (`crates/*`, `vendor/teams-engine/crates/*`), der Specs, Tickets und Live-Test-Notizen. Nichts wurde live gegen Teams ausgeführt. Zeilenangaben gelten für diesen Commit.
>
> Nächster Schritt im Skill-Flow: pro Welle `/grill-with-docs` → `/to-spec` → `/to-tickets` → `/implement-spec`. Dieses Dokument ist die Ideenliste, keine Spec.

## Kurzfassung

1. **Ein Absturz beim Speichern kann die App dauerhaft startunfähig machen.** `config.toml` wird nicht atomar geschrieben, und der Start panict bei defekter Config oder DB ohne Fenster.
2. **Der **Hub** blockiert den UI-Thread bei Netz.** Senden, Tippen, Lesen in Teams laufen synchron (bis 60 s bei Token-Reload); Slack, Matrix, Nextcloud Talk und Plugins laden alle 15 s synchron im Tick.
3. **Der Live-Test-Call-Stopp hat eine Code-Spur.** Die Bridge verwirft `Hangup` still, wenn sie keinen aktiven **Call** mehr kennt, und die Engine registriert laufende **Call**s nicht neu, wenn sich der Trouter-Endpoint ändert.
4. **Die Doku behauptet mehr als der Code tut.** SIP ist in Produktion ein Fake, «Start bei Anmeldung» speichert nur ein Bool, Bearbeiten/Löschen/Reaktionen/Antworten sind in den Providern fertig, aber ohne UI-Pfad.
5. **Lokale Angriffsfläche.** Chromium-Debug-Port ohne Token auf 127.0.0.1, fremde Meeting-Links im Teams-Profil, Datenordner mit Default-Umask, CalDAV sendet Passwörter an jedes Redirect-Ziel.

Was solide ist: SQL ist überall parametrisiert, TLS ist nirgends abgeschaltet, die In-Tree-Engine hält Tokens im Speicher und loggt sie nicht, GPUI rendert nur Text (kein HTML/WebView), MCP ist tatsächlich draft-only und opt-in. Kein Panic aus Netzeingaben gefunden.

**Quality-Gate:** grün auf f5e97936 (siehe `## Nachtrag`). Die Befunde sind also nichts, was fmt, Clippy oder die bestehenden Tests sehen.

---

## A. Fehler (Bugs)

Schwere: **P0** Datenverlust/Absturz/Sicherheit · **P1** sichtbarer Funktionsausfall · **P2** Ärgernis · **P3** Hygiene.
«(geprüft)» = im Code selbst nachgelesen, sonst Agenten-Befund mit Fundstelle.

### Start, Speicher, Datenverlust

| # | P | Befund | Fundstelle |
|---|---|---|---|
| A1 | P0 | `save_config` schreibt per `std::fs::write` (truncate + write), kein Temp-File/rename/fsync. Abbruch mittendrin = kaputte TOML. | `crates/xbabel-store/src/config.rs:479-488` |
| A2 | P0 | Start panict ohne Fenster bei defekter Config, defekter oder gesperrter DB (`expect("load hub config")`, `expect("open sqlite store")`, `expect("boot hub controller")`). Zusammen mit A1: ein Crash beim Speichern, und die App startet nie wieder. (geprüft) | `crates/xbabel-app/src/main.rs:1892-1907` |
| A3 | P0 | Vier `HubConfig`-Felder ohne `serde(default)` (`default_jitsi_base_url`, `work_default_calendar_id`, `personal_default_calendar_id`, `work_quiet_hours`); eine von Hand gekürzte Config parst nicht. | `config.rs:125-128` |
| A4 | P0 | SQLite ohne `busy_timeout`; `xbabel --mcp` öffnet dieselbe `hub.sqlite` schreibend, kein Single-Instance-Lock für zwei **Hub**s. SQLITE_BUSY schlägt sofort fehl. (geprüft) | `crates/xbabel-store/src/sqlite.rs:18-42`, `process_cmd.rs:147` |
| A5 | P0 | 17+ Store-Schreibvorgänge verwerfen ihr `Result` (`let _ =`), z. B. Konversationsmarkierungen, Archive-Walk, News. Verlorene Schreibvorgänge sind unsichtbar. | `chats/chat_list.rs:707,732,768`, `conversation_actions.rs:39,74,88,204,475`, `archive_walk.rs:260,437`, `today_news.rs:670` |
| A6 | P0 | **Transkript** geht still verloren, wenn `save_transcript` fehlschlägt (kein else-Zweig; Audio ist dann schon weg). Transkriptionsfehler werden ebenfalls verschluckt. | `controller/call_transcript.rs:349`, `:302` |
| A7 | P1 | «Alle Transkripte löschen» und andere Privacy-Aktionen verwerfen Fehler; Retention setzt `last_pass` vor dem Löschen, ein Fehlschlag wartet einen Tag. | `ui_settings/pages.rs:771,818`, `retention.rs:83` |
| A8 | P1 | 18 Settings-Writes `let _ = this.hub.set_…`: ein fehlgeschlagenes `persist_config` sieht aus wie gespeichert. | `ui_settings/pages.rs` (10×), `studio_cards.rs` (3×), `ui_settings/mod.rs:358`, `main.rs:417` |

### Calls (Teams Org / Personal / Tray)

| # | P | Befund | Fundstelle |
|---|---|---|---|
| A9 | P1 | **Live-Test-Stopp (2026-12-11):** Nach Beitritt+Verlassen des Webclients kam keine Signalisierung mehr an, Auflegen tat nichts. Code-Spur: (a) Die Bridge verwirft `Hangup`/`EndMeeting` im `other =>`-Zweig still, wenn `active_call` schon `None` ist, während der **Hub** lokal `Ended` setzt. (b) Bei `RealtimeEvent::Endpoint` überschreibt die Engine nur den gespeicherten Endpoint; laufende **Call**s behalten Callback-Links aus `callback_base(alter trouter_uri)`. Hypothese, live zu bestätigen. (geprüft) | `crates/xbabel-teams/src/org_call.rs:851-856,948-953,1137-1144`; `vendor/teams-engine/crates/calling/src/engine.rs:198-202,476` |
| A10 | P1 | `hangup_call`/`reject_call` geben `Err` zurück, **bevor** `end_call` oder Banner-Reset läuft; alle UI-Aufrufer verwerfen das Ergebnis. Ein fehlgeschlagenes Auflegen lässt den **Call** sichtbar live, ohne Meldung. | `controller/call.rs:463-483`, `main.rs:1360-1363`, `ui_calendar/today_slot.rs:175,278`, `ui_calendar/calls.rs:136,162` |
| A11 | P1 | Beenden über Tray legt nicht auf; Prozess endet nach ~18 s; SIGTERM lässt headless Teams-Chromium verwaist. | `docs/agents/live-call-test.md` |
| A12 | P1 | Per Link betretenes Meeting zeigt «No chat Conversation for this Call»; Lobby-Teilnehmer erscheint als normaler Chip; Engine kennt `Admit`/`AdmitAll`, der **Hub** bietet beides nicht. | `ui_call_cockpit/widgets.rs:419`, live-call-test.md |
| A13 | P1 | Kamera-`updateMediaDescriptions` geht nach erster Eskalation mit HTTP 406 verloren; Bildschirmfreigabe kommt ~7,4 s statt 4,6 s an. | live-call-test.md «Ältere offene Punkte» |
| A14 | P2 | Teams-Personal-**Call** blieb bei «Call dialing» 00:00 ohne Chat; nicht untersucht. Personal `dispatch_call_command` kennt nur `Dial` (keine Kamera, Share, Geräte). | `crates/xbabel-teams/src/personal_call.rs:654` |
| A15 | P2 | Meeting-Fenster-Mute/Leave blockieren UI bis ~5 s (CDP-Polling mit `thread::sleep`), Fehler still verworfen (Privacy: Mute kann fehlschlagen ohne Hinweis). | `main.rs:1384-1387`, `crates/xbabel-stage/src/chromium.rs:137,250`, `xbabel-core/src/cdp.rs:12,80-91` |
| A16 | P2 | Jitsi-Join kann in «Connecting» hängen: `connect_async` und XMPP-Login ohne Timeout. | `crates/xbabel-jitsi/src/live_ports.rs:68`, `meeting.rs:83-86` |
| A17 | P2 | `EndMeeting` ist nicht echt: fällt auf lokales `hangup()` zurück. | `org_call.rs:1213,1559` |

### Netz auf dem UI-Thread (verstößt gegen CODING_STANDARDS «no waiting on the UI side»)

| # | P | Befund | Fundstelle |
|---|---|---|---|
| A18 | P1 | Teams Org/Personal: `send_text`, `set_typing`, `mark_read`, Reaktionen, Edit, Delete, `preview_link`, Read-Receipts laufen über `run_on_runtime` → `block_on` auf dem GPUI-Thread. Enter im Composer = zwei serielle HTTPS-Roundtrips. Bei abgelaufenem Token wartet die **Session** bis `token_wait = 60 s`: **Fenster friert bis zu einer Minute.** | `org_chat/org_directory.rs:444-458`, `org_chat/mod.rs:692-704,1217-1228`, `personal_chat.rs:121-329`, `vendor/…/session/src/session.rs:52,409-418` |
| A19 | P1 | Slack, Matrix, Nextcloud Talk, IPC-Plugin implementieren kein `begin_background_*`; Liste, Öffnen, Senden, Lesen laufen synchron, auch alle 15 Ticks aus `poll_and_notify_reminders`. (geprüft: nur die beiden Teams-Provider überschreiben `begin_background_inbox_refresh`) | `xbabel-core/src/contracts.rs:168`, `open_conversation.rs:799-800,1023,1029`, `open_send.rs:129`, `hub_tick.rs:63-64` |
| A20 | P2 | `notify_rust::Notification::show()` (synchroner D-Bus-Call, 25 s Default-Timeout) im 1-s-Tick; `pw-dump` ohne Timeout auf Settings-Klick; `persist_config` synchron bei 77 Aufrufstellen. | `hub_tick.rs:35,130`, `ui_stage.rs:108`, `computer_call_devices.rs:135`, `hub_call_devices.rs:403-413` |
| A21 | P2 | Synchrones Disk-IO im Render: `AvatarCache::lookup` liest bis 2 Dateien pro Zeile pro Repaint (Chat-Liste, Today). | `chat_list.rs:383,426`, `xbabel-store/src/avatar_cache.rs:69-90` |
| A22 | P2 | Blockierendes IO (IMAP ohne Timeouts, reqwest-blocking, OAuth-Wait bis 120 s) auf GPUIs Background-Executor, der auch Timer, Tick-Loop und Bilddekodierung trägt. | `ui_settings/mod.rs:200-218,262`, `source_connect.rs:133-181`, `onboarding.rs:158,443,733`, `imap_mail.rs:146` |

### Veraltete Ergebnisse, Races, Zustandsfehler

| # | P | Befund | Fundstelle |
|---|---|---|---|
| A23 | P1 | Späte Live-Teams-Events landen auf einem entfernten oder neu angelegten **Account**: innere tokio-Tasks werden bei `detach_session` nicht abgebrochen; `apply_live_teams_event` prüft nicht, ob der **Account** noch konfiguriert ist; `first_free_number` vergibt freie Nummern erneut, also teilt ein neuer `teams-org-2` die ID des alten. (ID-Wiederverwendung geprüft) | `session_lifecycle.rs:352,390,468,524-557,719-825`, `xbabel-store/src/config.rs:397` |
| A24 | P1 | Kalender-Sync-Ergebnis wird angewendet, ohne zu prüfen, ob die **CalendarSource** noch live ist (Mail prüft das). Eine während des Fetch entfernte Quelle bringt ihre Events zurück. `Result` zusätzlich verworfen. | `hub_sync.rs:41-69`, `controller/settings.rs:1117`, `ui_settings/mod.rs:235,249` |
| A25 | P2 | Gleiches Muster bei News-Feeds (`finish_news_feed_sync` prüft nicht gegen `config.news_feeds`). | `controller/today_news.rs:646-679` |
| A26 | P1 | Render-Panic möglich: `today_actions()` und der Render rufen `Local::now()` zweimal; wechselt der Today-Slot zwischen beiden Aufrufen (Event beginnt/endet), schlägt `expect("Today action paint")`/`assert!` im Render zu. | `ui_calendar/mod.rs:53,57`, `today.rs:689,721`, `today_slot.rs:28` |
| A27 | P2 | `submit_onboarding` (695 Zeilen) ohne In-Flight-Guard: Doppelklick erzeugt doppelte **Account**s; `add_slack_account`/`add_caldav_sources` ohne Duplikat-Erkennung. | `ui_settings/onboarding.rs:90-785`, `controller/settings.rs:227,648` |
| A28 | P2 | `chat_error: Option<String>` mit 34 Schreibern, letzter gewinnt; Branching auf Fehlertext (`starts_with("presence choice rejected:\n")`). Fehler, die nur geloggt werden, erreichen die UI nie. | `open_conversation.rs:757-760` |
| A29 | P2 | Lokale Chat-Zeilen-ID `local-{len}` kann nach Reload kollidieren und eine frühere Zeile überschreiben. | `open_send.rs:136-147` |
| A30 | P2 | OAuth-Loopback gibt bei der **ersten** Verbindung auf (Browser-Preconnect, `/favicon.ico`, falscher `state`): Sign-in schlägt zufällig fehl, jeder lokale Prozess kann ihn abbrechen. | `crates/xbabel-calendar/src/google.rs:236-275` |

### Unbegrenztes Wachstum, Threads, Locks

| # | P | Befund | Fundstelle |
|---|---|---|---|
| A31 | P2 | Ein OS-Thread pro Bild-URL ohne Limit; `started`-Set nie geleert (kein Retry); `chat_media` hält alle Bildbytes + `Failed` für die ganze **Session**. | `personal_chat.rs:786-811`, `org_chat/mod.rs:541-560`, `ui_calendar/chat_media.rs:79`, `main.rs:198` |
| A32 | P2 | `live_conversation_lines` wächst unbegrenzt (nur Jitsi räumt), `upsert_chat_line` linear → O(n²). | `controller/mod.rs:321`, `chats/mod.rs:590` |
| A33 | P2 | Live-Event-Kanal `unbounded_channel` trägt `CallEvent::VideoReady`-Frames; bei UI-Stall wächst er unbegrenzt, Drain wendet den ganzen Rückstau in einem Update an. | `main.rs:373,557-569` |
| A34 | P2 | Diagnostics-Bridge: `log::set_max_level(Trace)`, `enabled()` immer true, jede hyper/h2/rustls-Zeile wird formatiert, Datei pro Zeile geöffnet/geschlossen unter globalem Mutex, auch auf dem UI-Thread; Lock auf dem Panic-Hook-Pfad. | `xbabel-core/src/diagnostics.rs:287-299,389-423` |
| A35 | P3 | 68 `.lock().expect(…)` in xbabel-teams auf UI-geteiltem Zustand: ein Worker-Panic vergiftet den Lock, der nächste UI-Tick panict. `org_listing::background_inbox.running` wird nach Panic nie zurückgesetzt → Org-Inbox refresht nie wieder. | `org_listing.rs:24-63`, `org_directory.rs:454` |
| A36 | P3 | Tray-D-Bus-Thread kann still sterben (200 ms Read-Timeout zwischen Teil-Reads desynchronisiert den Stream, `break` ohne Log). `dbus_unescape` slict `&str` an Nicht-Char-Grenze. | `linux_tray.rs:215,333-355`, `linux_dbus.rs:33,61-80` |

---

## B. Sicherheit und Privatsphäre

| # | P | Befund | Fundstelle | Fix-Richtung |
|---|---|---|---|---|
| B1 | P0 | **Chromium-Debug-Port ohne Auth auf 127.0.0.1.** Jeder lokale Prozess/Unix-User kann `/json/list` + `Runtime.evaluate` → MSAL-Tokens, Cookies, Senden als Nutzer. `pick_free_port` hat ein TOCTOU-Race. | `xbabel-teams/src/session.rs:94`, `xbabel-stage/src/chromium.rs:34`, `xbabel-core/src/cdp.rs:42-51` | `--remote-debugging-pipe` (FD 3/4) statt TCP |
| B2 | P0 | **Fremde Meeting-Links (Jitsi, Meet, Zoom) laufen im signierten Teams-Profil**, und `show_borrowed_session` navigiert sogar die laufende Teams-Seite auf den Fremd-Host. Host-Regeln (`starts_with("jitsi.")`, `/apps/spreed/`) sind fälschbar; `http://` akzeptiert. (geprüft) | `xbabel-core/src/browser.rs:77`, `xbabel-stage/src/chromium.rs:212-227`, `meeting_link.rs:60-71` | Eigene Partition pro Plattform+Host, nur https, niemals Teams-Page umnavigieren |
| B3 | P1 | **Datenordner mit Default-Umask (0644/0755):** `hub.sqlite` (Previews, Transkripte, Kontakte), `config.toml`, HubBackups, Teams-Profile (Cookies, MSAL). Nur `diagnostics.log` ist 0600. | `sqlite.rs:19-24`, `config.rs:479-487`, `hub_backup.rs:98-106,482-510`, `session.rs:386` | 0700 Ordner, 0600 Dateien, umask beim Start |
| B4 | P1 | **CalDAV sendet Basic-Auth an jedes Redirect-/href-Ziel** (anderer Host, https→http). CardDAV, Talk, Matrix akzeptieren `http://` mit Credentials. | `xbabel-calendar/src/caldav.rs:114-137,806-812` | Credentials nur bei gleichem Origin; https erzwingen ausser loopback |
| B5 | P1 | **HubBackup-Import führt Code aus:** `plugin_accounts[].command` wird ungeprüft übernommen; beliebige Keyring-Keys schreibbar; Argon2 am Minimum (19 MiB, t=2), keine Passphrasen-Prüfung. | `hub_backup.rs:396-416,553,642-697` | Plugin-Kommandos anzeigen/bestätigen, Keys gegen `account_secret_keys()` prüfen, Argon2 ≥ 64 MiB/t=3 |
| B6 | P1 | **News-Links gehen ungeprüft an `xdg-open`** (`file://`, `smb://`, Custom-Handler). | `xbabel-store/src/news.rs:137-145,216-235`, `platform.rs:313-323` | http/https-Allowlist in `open_url` |
| B7 | P1 | **MCP `create_draft` prüft `account_id`/`context_id`/`conversation_id` nicht;** bei Accept wird `open_conversation`-Fehler ignoriert und der Text landet im Composer der gerade offenen **Conversation** → Prompt-Injection kann Text an die falsche Person lenken. | `xbabel-babelfish/src/mcp.rs:232-297,374-456`, `controller/drafts.rs:210-226`, `ui_drafts.rs:194-199` | Validieren, bei Öffnen-Fehler nicht vorbefüllen |
| B8 | P2 | «Lokales LLM» nicht auf localhost begrenzt: `ollama_base_url` beliebig, http; ganze **Conversation**s gehen dorthin. | `config.rs:64`, `xbabel-babelfish/src/lib.rs:78-95` | Loopback/Unix-Socket erzwingen oder Warnung |
| B9 | P2 | Rohe Provider-/Browser-Fehlertexte (Response-Bodies, volle URLs mit `$filter=…emailAddress`) landen in DiagnosticEvents; `log`-Bridge leitet alle Dependency-Records weiter. | `status_error.rs:78,114`, `session_lifecycle.rs:367`, `diagnostics.rs:298-325` | Nur Code + Host loggen; Target-Allowlist |
| B10 | P2 | `#[derive(Debug)]` auf Structs mit Secrets (Google client_secret/refresh_token, IMAP, CardDAV, Matrix, Slack, SMTP). | `google.rs:43-48,278-282`, `imap_mail.rs:114-119`, `carddav.rs:45-49`, `matrix/lib.rs:400-405`, `slack/lib.rs:70-72`, `smtp_reply.rs:22` | Manuelles `Debug` mit Redaction (Vorbild `calling/src/relay.rs:25-32`) |
| B11 | P2 | IPC-Plugins voll vertraut: erben `DBUS_SESSION_BUS_ADDRESS` (= alle Keyring-Einträge lesbar), kein Sandbox, wählen eigenen **Context**, `read_line` ohne Limit, Child nie gekillt. MCP `Content-Length` ohne Limit. | `xbabel-plugin/src/lib.rs:84,100-123,266-271`, `mcp.rs:493-525` | `env_clear()`, Limits, Kill in `Drop` |
| B12 | P3 | Chromium `--password-store` nicht gepinnt (headless evtl. `basic` → MSAL-Cache-Cookie quasi Klartext). **Bitte verifizieren.** | `session.rs:92-106` | `--password-store=gnome-libsecret` explizit |
| B13 | P3 | Avatar-Cache-Fallback `/tmp/xbabel-avatars` (vorhersagbar, shared /tmp); Avatar-URLs auch über http. | `controller/avatars.rs:51-54`, `xbabel-mail/src/graph.rs:99` | `$XDG_RUNTIME_DIR`/`tempdir()` |
| B14 | P3 | MCP-Send-Sperre per `name.contains("send")`; heute durch strikte Allowlist sicher, bricht bei einem Catch-all-Arm. | `mcp.rs:209-215` | Nicht-gelistete Tools vor Dispatch ablehnen + Test `tools/list == tool_names()` |

**Entkräftet:** Der Graph-Token im OS-Keyring (alle 15 s) ist durch ADR-0015 ausdrücklich gedeckt; kein Verstoß gegen die Zero-Token-Regel. Offen bleibt nur, ob er in `account_secret_keys()` und damit im HubBackup sein soll.

**Credential-Lage (zur Orientierung):** Alle Passwörter/Tokens (Google, CalDAV, IMAP/SMTP, CardDAV, SIP, Matrix, Slack, Talk, Graph) liegen im OS-Keyring (`xbabel-store/src/secrets.rs`, kein Plain-File-Fallback); Teams-Cookies/MSAL im Chromium-Profil (Chromium-verschlüsselt); IC3/Spaces-Bearer, SkypeToken, TURN nur im Speicher. `config.toml` enthält nur Usernames/URLs; `hub.sqlite` keine Token-Spalten.

---

## C. Lücken: Behauptung vs. Code

| # | P | Behauptet | Tatsächlich | Fundstelle |
|---|---|---|---|---|
| C1 | P0 | FEATURES.md:77 «Natives SIP-Softphone (`rvoip-sip`)», README «Works», telephony-live `done` | **Fake in Produktion.** `FakeSipRegistrar` + `FakeSipCallProvider` fest verdrahtet, `place_call` springt ohne Netz auf `Connected`; `xbabel-sip` hängt nur von `xbabel-core` ab, `rvoip-sip` nur im Spike. Die Spec hielt die Doubles bewusst, die Doku zog nicht mit. (geprüft) | `controller/settings.rs:59`, `controller/mod.rs:785`, `xbabel-sip/src/lib.rs:96-104`, `spikes/sip-softphone/Cargo.toml:16` |
| C2 | P1 | README:54 Edit/Delete für beide Teams-Accounts | Provider fertig, **kein UI-Pfad**: `edit_message`, `soft_delete`, `undo` sind `cfg_attr(not(test), allow(dead_code))`. | `conversation_actions.rs:292,306,319` |
| C3 | P1 | Reaktionen, GIFs, Card-Aktionen, Antworten, Mentions, ScheduledMessages | Provider fertig, **nie aufgerufen**; Reaktionen nur lesend; `chats_scheduled_count` immer 0. | `conversation_actions.rs:383-425`, `chat_thread.rs:242,487` |
| C4 | P1 | Ältere Nachrichten | `load_older_open_lines` nur in Tests; kein Scroll-back in einer offenen **Conversation**. | `open_conversation.rs:921` |
| C5 | P1 | Settings-Schalter «Start bei Anmeldung» | Speichert nur ein Bool; kein XDG-Autostart; `launch_at_login` test-only. README:68 nennt Autostart noch «geplant». | `ui_settings/pages.rs:61`, `controller/startup.rs:13` |
| C6 | P2 | Interface-Sprache EN | «Kein Chat-Provider für dieses Konto» an 9 Stellen hart deutsch, 15 weitere in `people.rs`, `ProviderError::unsupported` formatiert «nicht unterstützt: …»; Fehler-Übersetzung per String-Präfix-Matching ist brüchig (Outlook-Decline-Text wird nicht erkannt). | `conversation_actions.rs:257-443`, `people.rs:701,760,1594`, `contracts.rs:48`, `copy_hub_2.rs:317-322` |
| C7 | P2 | Teams Personal Calls | Gate-Text «available in Wave 2 (teams.live.com not captured yet)» veraltet, erscheint wenn die Page noch nicht bereit ist. Read-Receipts gated, obwohl Engine sie als «researched» führt. Kein Realtime-Push (Polling). | `controller/catalog.rs:450-457`, `personal_chat.rs:553-556,1127` |
| C8 | P2 | Outlook-Einladungen | `decline_on_source` «not implemented». | `xbabel-calendar/src/sync.rs:528` |
| C9 | P2 | Jitsi nativ | Receive-only: keine eigene Kamera/Bildschirm; place/answer/reject Unsupported. | `xbabel-jitsi/src/colibri.rs:6`, `provider.rs:130-138` |
| C10 | P2 | Call-Features | `set_call_share_sound` ohne Aufrufer; `sip_call_devices()` ohne Aufrufer; `GraphContactsProvider` nicht verdrahtet; `TeamsCdpEndpoint` (Page-Bridge) komplett tot; Person-Sheet-Einstiege aus Call/Meeting test-only. | `call_media.rs:458`, `hub_call_devices.rs:257`, `xbabel-mail/src/graph.rs:335`, `xbabel-teams/src/chats.rs:20-80`, `people.rs:1212,1224,1551,1560` |
| C11 | P3 | Provider-Parität | Slack/Matrix/Talk: nur list/read/send/mark-read; keine Avatare, **Presence**, Suche, Attachments (kein Provider kann hochladen). Google Meet, Zoom, BBB nur **MeetingStage**. | `xbabel-core/src/contracts.rs:109-470` |

Die Provider-×-Fähigkeiten-Matrix im Detail steht im Agentenbericht; Kurzform: Teams Org ist voll, Teams Personal ~60 %, Slack/Matrix/Talk ~30 %, SIP 0 % echt.

---

## D. Architektur und technische Schuld

| # | Befund | Fundstelle |
|---|---|---|
| D1 | `HubController` hat 166 Felder, 104 `impl`-Blöcke in 98 Dateien; `XbabelHubView` 86 Felder. Funktionen > 150 Zeilen: `search_palette` 332, `attach_session` 212 (tokio 5-fach verschachtelt), `boot_with_stage` 207, `create_event_into` 193; `render_call_media_stage` 1119, `render_chats` 869, `submit_onboarding` 695. | `controller/mod.rs:236-491`, `palette.rs:77`, `session_lifecycle.rs:286`, `ui_call_cockpit/media.rs:5` |
| D2 | **413 von 3117 App-Tests (13 %) sind Quelltext-Scans** (`include_str!` + Substring), keine Verhaltenstests; kein GPUI-`TestAppContext`-Render-Test. UI-Dateien ohne jeden Test: `today_news.rs` (612), `news_feeds.rs` (501), `ui_drafts.rs`, `chat_media.rs`. | `controller/tests/calendar_shell.rs:4-17` |
| D3 | Provider-Logik leckt in den **Hub**: 265 Provider-Referenzen in 34 Controller/UI-Dateien; `HubConfig` hält ein `Vec` pro Provider → 9-fache Fan-outs (`remove_account`); Built-in-Provider als Strings (`ExternalPlugin("caldav")` ×16). | `controller/settings.rs:788-835`, `config.rs:124-150` |
| D4 | Store-Migrationen ad hoc: kein `user_version`/Migrationstabelle; `ALTER TABLE` per `PRAGMA table_info`; zwei Table-Rebuilds als `execute_batch("BEGIN;…COMMIT;")` ohne ROLLBACK-Pfad → Fehler landet im Start-Panic (A2). Alt-Schema-Tests nur für `conversations` und `unified_events`. | `sqlite.rs:129-286`, `sqlite_event_search.rs:76-85` |
| D5 | Windows kompiliert nicht (`std::os::unix` ohne cfg in `xbabel-core/diagnostics.rs:379,563`; `linux_tray`/`linux_hotkeys`/`linux_dbus` ohne cfg in `main.rs:12-14`); macOS kompiliert, aber Tray, Hotkeys, `xdg-open`, Chromium-Suche (`/usr/bin`), `pw-cat`, `/proc`, `hyprctl` tun nichts. Passt zu FEATURES P3 «Plattform-Parität», aber `test_stderr` (PTY-FFI) ist `pub` im Release-Build. | `xbabel-core/src/platform.rs:315`, `cdp.rs:29-38`, `shell_window.rs:89` |
| D6 | Datei-Deckel: 10 eingefrorene Dateien exakt am Limit (`settings_accounts.rs` 1669, `people.rs` 1601, `org_call.rs` 1574 als Split-Kandidaten); 17 Dateien zwischen 1100 und 1200. **Die Engine unter `vendor/teams-engine/crates/` ist vom Deckel-Guard nicht erfasst** (`signaling.rs` 2221, `sdp.rs` 1956, `signaling_loop.rs` 1648). | `scripts/guard-allowlists/rust-file-ceilings.txt` |
| D7 | `controller-wall-clock.txt`: 12 Produktions-Reads (Today, Kalender, Drafts, Tray, Palette) machen Zeitlogik untestbar; ~19 Test-Einträge sind Flake-Quellen. | Allowlist |
| D8 | Dependencies: reqwest 0.12 + 0.13 (+ gpui-Fork), tungstenite 0.26/0.28, rand 0.8/0.9/0.10, drei TLS-Stacks (rustls-ring, rustls-aws-lc, native-tls/OpenSSL); `imap 2.4.1`/`imap-proto 0.10` alt und gepatcht. | `Cargo.lock`, `[patch.crates-io]` |
| D9 | Test-Leak: `xbabel-core/src/diagnostics/tests.rs:999-1008` liest das echte `~/.local/share/xbabel/diagnostics.log`. | |

---

## E. Offene Owner-Entscheidungen (bestehende Tickets)

- `calendar-grid/09`: Blendet der Links-Spalten-Toggle einer **CalendarSource** Events auch in Today, Palette und Call-Cockpit aus (heute ja)?
- `calendar-grid/10`: Mehrtages-Balken im Monat ganz verstecken, wenn ein Tag voll ist (heute ja), oder stückweise zeigen?
- `call-frame-budget/09`: Ursache für 2–6 fps und chatsvc 429 während eines echten **Call**s messen (needs-triage).
- `call-frame-budget/02`, `/06`, `calendar-grid/08`, `readme-screenshots/03,07,08`, `public-release/06`: nur Owner-Handschritte.

---

## Plan

Reihenfolge nach Schaden × Aufwand. Jede Welle wird eine Spec unter `docs/specs/<slug>/` mit Tracer-Bullet-Tickets. Wellen 0 und 1 sind klein und sollten vor dem Public-Cutover (`public-release/06`) landen. Welle 3 ist Pflicht **vor** dem Public-Gang.

### Welle 0 · `hub-store-resilience` (P0, klein, 1–2 Tage)

«spec'd: hub-store-resilience» — [Spec](../specs/hub-store-resilience/spec.md), alle acht Tickets `done` (A4: der Busy-Timeout galt schon, rusqlite setzt 5 s).

Ziel: Kein Datenverlust, kein Start-Panic, kein stiller Fehlschlag beim Speichern.

1. `save_config`: Temp-File + `sync_all` + rename (Vorbild `avatar_cache.rs:234`); `.bak` behalten. Test: abgebrochener Write lässt alte Datei intakt. (A1)
2. Start ohne Panic: `load_config`/`SqliteHubStore::open`/`boot` → Fenster mit Notice («Config defekt, Backup unter …», «DB gesperrt von PID …») statt `expect`. `serde(default)` auf die vier Felder. (A2, A3)
3. SQLite `busy_timeout(5 s)`; Single-Instance-Lock (Lockfile im Data-Dir); `--mcp` öffnet read-only oder über den laufenden **Hub**. (A4)
4. Store-Writes: alle `let _ =` auf `store.*`/`persist_config` → `diagnostics::record` + `chat_error`/Settings-Notice. Guardrail: `scripts/check-agent-guardrails.sh` verbietet neues `let _ = …store…` (Allowlist für Teardown). (A5, A7, A8)
5. **Transkript** bei Save-Fehler im Speicher behalten mit «nicht gespeichert»-Flag, Retry im Tick, Fehler anzeigen. Retention `last_pass` erst nach Erfolg. (A6, A7)
6. Today-Paint: `now` einmal pro Frame nehmen und durchreichen; `assert!`/`expect` im Render streichen. (A26)
7. OAuth-Loopback: schleifen bis `GET /callback` mit passendem `state`, 404 für den Rest. (A30, B-Fund 14)

### Welle 1 · `call-end-and-signaling` (P1, mittel, braucht Owner-Live-Test)

Ziel: Ein **Call** lässt sich immer beenden, und der Live-Test-Stopp ist verstanden.

«spec'd: call-end-and-signaling» — [Spec](../specs/call-end-and-signaling/spec.md), Tickets 01–06 `done` (06: Lobby-Leiste mit «Zulassen»/«Alle zulassen»); 07 wartet auf die Live-Prüfung des Owners, der Link-Join-Chat (A12, zweite Hälfte) bleibt offen.

1. Bridge: `Hangup`/`EndMeeting` ohne `active_call` → `CallEvent::State(Ended)` senden statt still verwerfen; **Hub** setzt `Ended` erst auf das Event, nicht blind lokal. Headless-Test an der Bridge-Seam. (A9a)
2. Hub: `hangup_call`/`reject_call` reissen lokale Medien **immer** ab, Fehler gehen in den Call-Banner; «Beenden erzwingen» nach Fehlschlag. UI-Aufrufer dürfen das `Result` nicht verwerfen (Guardrail). (A10)
3. Engine: bei `RealtimeEvent::Endpoint` mit geänderter `trouter_uri` laufende **Call**s neu registrieren (Callback-Links aktualisieren oder `conversationUpdate`-Re-Subscribe) und das Event in den Timeline-Trace schreiben. Live nachstellen (Owner, `debug/c4s1-probes.patch`). (A9b)
4. Tray-Quit und SIGTERM: erst `Hangup` mit Timeout (2 s), dann Chromium-Kinder beenden, dann Prozess. Test: Quit mit aktivem **Call** schickt `Hangup` vor `stop`. (A11)
5. Lobby-Kennzeichnung am Chip + `Admit`/`AdmitAll` als Hub-Aktionen (Engine-Kommandos existieren). Link-Join: **Conversation** aus dem Meeting-Thread-ID auflösen statt «No chat Conversation». (A12)
6. Timeouts: Jitsi `connect_async` + XMPP-Login (`tokio::time::timeout` → `Unavailable`). (A16)
7. `EndMeeting` echt senden oder aus dem Menü nehmen. (A17)
8. Danach `call-frame-budget/06` und `/09` schliessen (Owner-Messung).

Offen für `/grill-with-docs`: Personal-Call «Call dialing 00:00» (A14) separat untersuchen oder hier?

### Welle 2 · `network-off-the-chat-mutations` (P1, gross, Folge der zwei Responsiveness-Specs)

> **Spezifiziert 2026-12-13** ([spec](../specs/network-off-the-chat-mutations/spec.md), `ready-for-agent`, elf Tickets unter `issues/`): Die Spec `network-off-the-chat-mutations` umfasst nur die Chat-Pfade, Punkte 1 und 2 (A18, A19, A29) plus Öffnen, mark-read und den Tick-Health-Check der Nicht-Teams-Provider. Entscheidungen: [ADR-0038](../adr/0038-chat-actions-through-one-background-pair.md), Glossar **PendingMessage**. Punkte 3–8 sind **Welle 2b, noch nicht spezifiziert**: `network-off-the-hub-edges` (3, 4: Stage Mute/Leave, `pw-dump`, `notify_rust`, IMAP-Timeouts, `persist_config`, AvatarCache) und `hub-state-hygiene` (5–8: Stale-Guards, **Account**-ID-Wiederverwendung, Grenzen, Diagnostics-Bridge, Onboarding-Guard).

Ziel: Keine Netz-, D-Bus- oder Subprozess-Wartezeit mehr auf dem UI-Thread, und kein verspätetes Ergebnis landet im falschen Zustand.

1. `ChatProvider`-Mutationen (send, typing, mark_read, reaction, edit, delete, preview) als `begin_*`/`take_*` wie `begin_history_load`; optimistische lokale Zeile mit monotoner ID; `set_typing(false)` nach Send entfällt. Teams Org + Personal. (A18, A29)
2. Slack, Matrix, Talk, Plugin: `begin_background_inbox_refresh`, `begin_background_open`, `begin_background_send`, `begin_background_mark_read` implementieren (je ein Worker-Thread + Slot, Vorbild Teams). Oder: den Default im Contract so bauen, dass jeder synchrone Provider automatisch in einen Worker gewickelt wird (ein Adapter statt vier Implementierungen). (A19)
3. Stage-Kommandos (Mute/Leave), `pw-dump`, `notify_rust`, `persist_config` auf den Background-Executor; IMAP Connect/Read-Timeouts; lange Blocking-Jobs auf `spawn_blocking` statt GPUI-Pool. (A15, A20, A22)
4. `AvatarCache::lookup` memoisieren (Invalidierung durch Worker). (A21)
5. Stale-Guards: Kalender-Sync und News-Sync prüfen gegen live Quellen (wie Mail); `apply_live_teams_event` prüft **Account**-Generation; `detach_session` bricht Kinder ab (`CancellationToken`); **Account**-IDs nie wiederverwenden (monotoner Zähler in `HubConfig`). (A23, A24, A25)
6. Grenzen: `chat_media` LRU (Bytes-Cap), `live_conversation_lines` Cap pro **Conversation** + Clear bei History-Reload, Medien-Fetch über Semaphore statt Thread pro URL mit Retry, Video-Frames über bounded Channel mit Drop-Oldest. (A31–A33)
7. Diagnostics-Bridge: Filter in `enabled()`, `max_level` aus Filter, offenes `BufWriter`-Handle, `into_inner` statt `expect` auf Locks (auch in xbabel-teams). (A34, A35)
8. `submit_onboarding` In-Flight-Guard + Duplikat-Erkennung. (A27)

### Welle 3 · `local-attack-surface` (P0/P1, Pflicht vor Public-Gang)

«spec'd (erster Teil): local-attack-surface» — [Spec](../specs/local-attack-surface/spec.md) deckt B3, B4 (CalDAV/CardDAV), B6, B10, B13, alle fünf Tickets `done`; Punkte 1, 2, 5, 7, 8 und B9/B12 bleiben für eigene Specs.

«spec'd: cdp-pipe» — [Spec](../specs/cdp-pipe/spec.md) deckt B1 (Punkt 1), alle vier Tickets `done`; kein TCP-Fallback, die Entwickler-Proben mit `CDP_ENDPOINT` bleiben Werkzeuge.

«spec'd: meeting-stage-isolation» — [Spec](../specs/meeting-stage-isolation/spec.md) deckt B2 (Punkt 2), beide Tickets `done`; die Erkennung bleibt eine Heuristik, die Partition folgt dem Host.

«spec'd: hub-backup-import-hardening» — [Spec](../specs/hub-backup-import-hardening/spec.md) deckt B5 (Punkt 5), beide Tickets `done`; der Teams-Graph-Token bleibt im versiegelten **HubBackup** (kurzlebig, ADR-0015).

«spec'd: babelfish-plugin-limits» — [Spec](../specs/babelfish-plugin-limits/spec.md) deckt B7, B8, B11, B14 (Punkte 7 und 8), alle vier Tickets `done`; ein Plugin-Sandbox (Namespaces, seccomp) bleibt offen.

«spec'd: local-attack-surface-2» — [Spec](../specs/local-attack-surface-2/spec.md) deckt B4 (Talk, Matrix), B9, B12 (Punkte 4, 9, 10), alle drei Tickets `done`. Damit ist jeder Punkt der Welle 3 spec'd; offen bleiben die Live-Prüfungen des Owners.

1. **Chromium-Debugging über Pipe** (`--remote-debugging-pipe`, FD 3/4) für Teams-**Session**s und **MeetingStage**; `cdp.rs` bekommt einen Pipe-Transport. Fallback TCP nur mit Opt-in-Flag. (B1) *Grösster Posten; ggf. Spike unter `spikes/cdp-pipe`.*
2. **MeetingStage-Partitionen:** eigene Partition pro Plattform+Host für Jitsi/Meet/Zoom; `show_borrowed_session` nur für Teams-Hosts; `https` Pflicht; Host-Regeln auf exakte Suffix-Matches. (B2)
3. Dateirechte: Data-/Config-/Profile-Ordner 0700, Dateien 0600, `umask(0o077)` beim Start; Backup-Import setzt Rechte. (B3)
4. CalDAV/CardDAV/Talk/Matrix: Credentials nur bei gleichem Origin, https erzwingen ausser loopback; Redirect-Hop mit Host-Wechsel ohne Auth. (B4)
5. HubBackup-Import: Plugin-Kommandos anzeigen und bestätigen, Keyring-Keys gegen `account_secret_keys()` filtern, Argon2 64 MiB/t=3, Mindest-Passphrase. Graph-Token aus dem Backup nehmen (ADR-0015 ergänzen). (B5)
6. `open_url`: Scheme-Allowlist http/https zentral in `XdgUrlOpener`. (B6)
7. MCP: `create_draft` validiert Account/Context/Conversation; Accept ohne geöffnete **Conversation** verweigert Prefill; `ollama_base_url` nur loopback oder Warnung; Tool-Dispatch nur für `tool_names()`; Framing-Limit 8 MiB. (B7, B8, B14, B11)
8. Plugins: `env_clear()` + Minimal-Env, Zeilen-/Zeitlimit, Kill in `Drop`, **Context** aus Config statt vom Plugin. (B11)
9. Redaction: manuelles `Debug` für alle Secret-Structs; Diagnostics loggen Code+Host statt Body/URL. (B9, B10)
10. Klein: `--password-store` pinnen (verifizieren), Avatar-Fallback in `$XDG_RUNTIME_DIR`, Avatar-URLs https. (B12, B13)

### Welle 4 · `claims-match-code` (P1, Doku + Entscheidungen, klein bis mittel)

«spec'd: claims-match-code» — [Spec](../specs/claims-match-code/spec.md), alle sieben Tickets `done`. SIP ist als Vorschau ohne Netz und Ton beschriftet (Owner-Entscheid 2026-12-14); die übrigen deutschen **Provider**-Texte im Hub-Controller sind per Guardrail eingefroren; Personal-Lesebestätigungen, `GraphContactsProvider`, `set_call_share_sound`, `sip_call_devices` und die Person-Sheet-Einstiege bleiben für eigene Specs.

1. **SIP ehrlich machen:** Entscheidung des Owners: (a) rvoip aus dem Spike in `xbabel-sip` verdrahten (neue Spec `sip-live-registrar`, gross), oder (b) SIP in FEATURES/README als «Vorschau, ohne Audio» kennzeichnen und den Dialer im **Hub** als solche beschriften. Bis dahin FEATURES.md:77 korrigieren. (C1)
2. «Start bei Anmeldung»: XDG-Autostart-Eintrag schreiben/löschen (`~/.config/autostart/xbabel.desktop`) oder Schalter entfernen. (C5)
3. Personal-Gate-Text aktualisieren; Personal Read-Receipts freischalten (Engine researched). (C7)
4. Alle hart deutschen Fehlerliterale in den Katalog (`copy_hub_*`); `ProviderError::unsupported` sprachneutral mit Code, Übersetzung über Code statt Präfix-Matching. Guardrail: kein deutsches Literal in `controller/`. (C6)
5. Outlook `decline_on_source` umsetzen oder Button ausblenden. (C8)
6. Totcode entscheiden: `TeamsCdpEndpoint` löschen; `GraphContactsProvider` in eine Spec «Microsoft-Kontakte» oder löschen; `set_call_share_sound`, `sip_call_devices`, Person-Sheet-Einstiege verdrahten oder streichen. (C10)
7. README:66/68 aktualisieren (Sync-Intervall und Zeitzone existieren).

### Welle 5 · `chat-actions-in-the-hub` (P1, Feature, mittel) — der günstigste Produktgewinn

«spec'd: chat-actions-in-the-hub» — [Spec](../specs/chat-actions-in-the-hub/spec.md), alle fünf Tickets `done`: Antworten, Bearbeiten, Löschen mit Rückgängig, drei Reaktionen und ältere Nachrichten für Teams-**Account**s. Erwähnungen, GIF und geplante Nachrichten aus dem **Hub** bleiben offen (je ein Picker).

Die Provider können es schon, nur der **Hub** nicht: Bearbeiten, Löschen (mit Undo), Reaktionen setzen, Antworten mit Zitat, Mentions, GIF, geplante Nachrichten, ältere Nachrichten laden. Hub-Seam-Tests nach `issue-tracker.md` (UI-Datei + `main.rs` ruft Controller). (C2–C4)

### Welle 6 · Pflege (`/improve-codebase-architecture`, laufend)

- Datei-Deckel-Guard auf `vendor/teams-engine/crates/` ausdehnen (eigene Allowlist); `settings_accounts.rs`, `people.rs`, `org_call.rs` splitten. (D6)
- Migrationstabelle (`user_version`) + Alt-Schema-Tests für jede Tabelle; Rebuilds in echter Transaktion mit Rollback. (D4)
- Quelltext-Scan-Tests schrittweise durch Controller-Verhaltenstests ersetzen; mindestens `today_news.rs`, `news_feeds.rs`, `ui_drafts.rs`, `chat_media.rs` testen. (D2)
- Wall-Clock-Allowlist abbauen (Clock-Injection für Today/Kalender/Drafts/Tray/Palette). (D7)
- `cfg(target_os)` für Unix-only Module; `test_stderr` hinter Feature. (D5)
- Dependency-Dedupe: tungstenite 0.28, rand, base64; reqwest-Angleich mit Engine. (D8)
- Provider-Fan-out in `HubConfig` durch eine `accounts: Vec<AccountConfig>` mit Enum ersetzen (ADR). (D3)

---

## Methode

- Vier parallele Lese-Audits (Robustheit, Lücken/Totcode, Sicherheit, Tests/Architektur) über `crates/*` und `vendor/teams-engine/crates/*`; Stichproben der schwersten Befunde von Hand nachgelesen («geprüft»).
- Quellen: `docs/FEATURES.md`, `docs/specs/README.md`, alle offenen Tickets, `docs/agents/live-call-test.md`, `debug/call-signaling-stop`.
- Nicht gemacht: Live-Tests gegen Teams, Jitsi oder SIP; dynamische Analyse; Fuzzing.

## Nachtrag

- Quality-Gate (`./scripts/quality-gate.sh` auf f5e97936, 2026-12-13): **OK**. fmt, Clippy `-D warnings`, `--check` grün; 179 Test-Binaries, 5208 Tests bestanden, 0 fehlgeschlagen, 4 ignoriert (Jitsi-Live, zwei Timing-Tests, Kamera). Einzige Warnung: `webrtc-sys` ohne `cuda.h` (kein NVidia-Encoder), erwartet.

## Briefing für Cloud-Agenten

Ein Agent pro Welle, nie zwei Wellen gleichzeitig, die dieselben Dateien berühren (Welle 0 und 2 teilen `controller/chats/*`; Welle 1 und 2 teilen `org_call.rs`). Reihenfolge: 0 → 1 → 3 → 4 → 2 → 5. Vorlage:

```
Lies zuerst AGENTS.md, dann docs/audit/2026-12-13-fehler-luecken-plan.md.
Du bearbeitest Welle <N> «<slug>» aus dem Plan, sonst nichts.

1. /grill-with-docs auf Welle <N>: kläre offene Fragen der Welle, trage Entscheidungen
   in GLOSSARY.md / docs/adr/ ein. Fragen, die nur der Owner beantworten kann
   (Abschnitt E, SIP-Entscheidung), nicht raten: als Annahme notieren und weiterarbeiten.
2. /to-spec → docs/specs/<slug>/spec.md, dann /to-tickets → docs/specs/<slug>/issues/NN-*.md.
   Jedes Ticket nennt seine Seam (Hub oder Provider) nach docs/agents/issue-tracker.md.
3. /implement-spec auf Branch feat/<slug>. TDD ist Pflicht: RED vor GREEN, keine
   Ausnahme. Quality-Gate ./scripts/quality-gate.sh und
   ./scripts/check-agent-guardrails.sh müssen grün sein, bevor ein Ticket done ist.
4. Zum Abschluss: spec.md auf done, docs/FEATURES.md aktualisieren, im Audit-Dokument
   die Welle als «spec'd: <slug>» markieren, /code-review über den Integration-Branch,
   PR gegen main öffnen (nicht mergen), /retro.

Regeln: Zero-Token-Regel (ADR-0004/0018), keine Secrets committen, Datei-Deckel 1200,
Glossar-Begriffe aus GLOSSARY.md, keine neuen `let _ =` auf Store-Writes.
Fundstellen im Audit gelten für Commit f5e97936; prüfe Zeilennummern nach.
```
