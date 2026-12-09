# xbabel — Feature-Inventar & Status-Tracker

> **Stand:** 2026-12-08 · **Branch:** `main`
> **Live-Seam-Quelle:** [docs/specs/README.md](specs/README.md) · **Domänenvokabular:** [GLOSSARY.md](../GLOSSARY.md) · **Architektur:** [docs/adr/](adr/)

---

## Status-Dashboard

| Kennzahl | Stand | Quelle |
| :--- | :--- | :--- |
| **Spezifikationen (`docs/specs/*/spec.md`)** | **50 / 53 fertig (`done`)** | [docs/specs/README.md](specs/README.md) |
| **Umsetzungs-Tickets (`docs/specs/*/issues/*.md`)** | **298 / 307 abgeschlossen (`done`)** | Alle Ticket-Dateien unter `docs/specs/` |
| **Aktive Feature-Branches / Worktrees** | **0 offen** (`main` sauber) | `git branch --list 'feat/*'`, `git worktree list` |
| **Architekturentscheidungen (ADRs)** | **38 ADRs** (`0001`–`0035`, inkl. Doppelnummern `0019`/`0021`/`0029`) | [docs/adr/](adr/) |
| **Workspace-Crates** | **13 Crates** (`xbabel-app` bindet alle 12 Bibliotheks-Crates ein) + **3 In-Tree Teams-Engine-Crates** | [Cargo.toml](../Cargo.toml) |

**Pflege-Hinweis:** Diese Datei fasst den verifizierten Ist-Stand aus Specs, Tickets, ADRs und Code zusammen und wird beim Abschluss jeder Spec verbindlich aktualisiert (siehe [issue-tracker.md](agents/issue-tracker.md)). `scripts/check-agent-guardrails.sh` prüft automatisch, dass kein Spec-Slug aus [docs/specs/README.md](specs/README.md) hier fehlt. Neue Ideen können direkt ganz unten in der **Wunschliste / Neue Ideen (Backlog)** ergänzt werden.

---

## Nächste Welle (Priorität 1)

Diese vier Punkte stehen als Nächstes an (`P1` = Jetzt, `P2` = Danach, `P3` = Später):

- [x] `[P1]` **Obsidian-Craft-Feinschliff für die restlichen Haupt-Screens** — Personen mit Kopfzeile, Zähler, Zeilenkarten, Verzeichnis-Gruppe und ruhigen Leerzuständen; Kalender-Chevrons; Chats/Gruppen/Kanäle mit Sektions-Icon, Ungelesen-Pill und Icon-Buttons; Settings-Navigation mit Icons und Champagne-Balken ([obsidian-remaining-screens](specs/obsidian-remaining-screens/spec.md), [hub-obsidian-craft](specs/hub-obsidian-craft/spec.md))
- [x] `[P1]` **Befehlspalette: Chats, Kanäle und Personen** — `Ctrl+K` findet gecachte **Conversation**s, Teams-Org-**Channel**s und **Person**s und öffnet die bestehende Zeile ([command-palette-search](specs/command-palette-search/spec.md))
- [x] `[P1]` **Presence-Publikation an Teams Org** — Die Tray-Wahl (Available/Busy/Away/Offline) geht über den Teams-Presence-Dienst (`forceavailability`) der laufenden Org-**Session** ins Netz; die eigene **Presence** wird beim Anhängen gelesen ([presence-publication](specs/presence-publication/spec.md), [ADR-0027](adr/0027-one-presence-choice-for-publishing-accounts.md), [ADR-0031](adr/0031-org-presence-is-forced-availability.md))
- [ ] `[P1]` **Anruftöne (CallTones) & hörbarer Ringtone** — Jeder **Call** ist heute stumm. Der **Hub** spielt Freiton, Besetztton und Auflegeton (CEPT 425 Hz) selbst auf dem Lautsprecher des **Call**s, für Teams Org und Teams Personal. Der eingehende **Ringtone** wird endlich hörbar (telephony-live 02 wieder geöffnet). Ein Ton vom Netz (`noRingBack`, SIP 183) hat Vorrang ([call-tones](specs/call-tones/spec.md), [ADR-0035](adr/0035-the-hub-plays-call-tones.md))

---

## Fertige Features

### 1. Hub Shell, Navigation, Layout, Obsidian Craft UI & Tray

- [x] **Hub Shell, Konfiguration, SQLite & Command Palette** — Grundgerüst des **Hub** in Rust/GPUI mit lokaler Konfiguration, SQLite-Cache, Offline-FTS-Suche und universeller `Ctrl+K`-Command-Palette ([hub-calendar-stage](specs/hub-calendar-stage/spec.md), [ADR-0002](adr/0002-rust-gpui-greenfield-and-linux-first.md), [xbabel-app](../crates/xbabel-app/src/ui_palette.rs), [xbabel-store](../crates/xbabel-store/src/sqlite.rs))
- [x] **Obsidian Craft Surface System & Inset Workspace** — Neutrales Obsidian/Graphit-Farbsystem (`#0A0C0F` → `#191E27`), 1px Hairline-Rahmen, Champagne Gold (`#D4A84B`), gebündelte Fonts (`Inter`, `JetBrains Mono`), Lucide-SVG-Icons, segmentierter **Context**-Umschalter (`Alle | Arbeit | Privat`) und Live-Meeting/Call-Pill in der Topbar ([hub-surface-system](specs/hub-surface-system/spec.md), [hub-obsidian-craft](specs/hub-obsidian-craft/spec.md), [hub-reference-surfaces](specs/hub-reference-surfaces/spec.md), [ADR-0017](adr/0017-hub-surface-system.md), [ADR-0025](adr/0025-obsidian-craft-surface-system.md), [surface](../crates/xbabel-app/src/surface/mod.rs))
- [x] **Echte Profilbilder & Team-/Channel-Logos (Welle 1)** — XDG-Disk-Cache (`AvatarCache`, 7-Tage-TTL, 24h-404-Negativ-Cache, ausserhalb `HubBackup`), Teams-Org Personen-Avatare & Team-Logos (`groups/{team_id}/photo/$value`), Google/Graph-Kontaktbilder, nicht-blockierender Hintergrund-Loader mit 5-Minuten-Fehler-Backoff und gemeinsame Obsidian-Komponente (`Circle` für **Person**s, `Squircle` 6px für Teams/**Channel**s) in Chats, Gruppen, Kanälen, Personen, **Today** und **Call** Cockpit ([avatars-and-channel-logos](specs/avatars-and-channel-logos/spec.md), [avatar_cache.rs](../crates/xbabel-store/src/avatar_cache.rs))
- [x] **Avatare für Consumer-Participants (Welle 2: Teams Personal)** — Ein **Avatar** pro **Participant**, Schlüssel `participant:<mri>` über beide Teams-**Account**-Arten; Lieferung nach MRI-Art: `8:live:` über den Teams-Personal-MT-Proxy `profilepicturev2` (`imageUri` aus `fetchShortProfile`, binärer Seiten-Fetch, 240×240), `8:orgid:` über Teams Org, Bots nie; Einreihung nur bei verbundener **Session**, keine Platzhalter vom **Provider**; sichtbar in Chats, Kopf, Stream-Absendern, **Today**, **Call** Cockpit und **People** ([teams-personal-avatars](specs/teams-personal-avatars/spec.md), [ADR-0032](adr/0032-one-avatar-per-participant-from-the-account-that-serves-it.md))
- [x] **Icon-Rail & 9-Sektionen-Navigation** — Schmale Icon-Rail mit Tastaturkürzeln `1`–`9` (Today, Kalender, Chats, Gruppen, Kanäle, Personen, Calls, Entwürfe, Settings), ungelesenen Zähler-Badges pro Liste und **Context**-Filterung ([chats-groups-channels](specs/chats-groups-channels/spec.md), [ADR-0023](adr/0023-icon-rail.md), [ADR-0029](adr/0029-chats-groups-and-channels-rail.md))
- [x] **Shell-Layout-Geometrie & unabhängiger Spalten-Scroll** — Definierte Mindest-Fenstergrösse, Fill-vs.-Measure-Regeln sowie eigenständige Scroll-Verantwortung für jede Spalte (Settings-Panes, Drafts, Calls, Listen) ([hub-shell-layout](specs/hub-shell-layout/spec.md), [column-scroll-contract](specs/column-scroll-contract/spec.md), [ADR-0020](adr/0020-hub-shell-layout-geometry.md), [ADR-0021](adr/0021-column-scroll-contract.md))
- [x] **Linux System Tray & Fenster-Toggle** — StatusNotifier-Tray-Icon mit Anzeige für Klingeln, laufenden **Call** und Ungelesen-Status; Fenster ein-/ausblenden, Schnellzugriffe (Termin, Call, Settings, Beenden) sowie **Presence**-Untermenü mit einheitlicher Hub-Regel und automatischem `InCall`-Status ([telephony-focus](specs/telephony-focus/spec.md), [telephony-live](specs/telephony-live/spec.md), [tray-window](specs/tray-window/spec.md), [ADR-0026](adr/0026-tray-toggles-the-hub-window.md), [ADR-0027](adr/0027-one-presence-choice-for-publishing-accounts.md), [linux_tray.rs](../crates/xbabel-app/src/linux_tray.rs))

### 2. Today (Executive Briefing)

- [x] **Today als Startsektion** — Zweispalten-Startansicht für den aktuellen lokalen Tag mit Tages-Agenda, Hero-Slot, Inline-Inspektor und Ungelesen-Spalte ([today](specs/today/spec.md), [ADR-0014](adr/0014-today-landing-section.md), [today.rs](../crates/xbabel-app/src/ui_calendar/today.rs))
- [x] **Obsidian Executive Briefing (Header, 4-Zustands-Hero & Temporale Agenda)** — Lokalisierter Tages-Header mit Datum, Zusammenfassungs-Chips und `+ Termin`-Aktion; 4-Zustands-Hero-Slot (nächstes/laufendes Meeting, aktiver **Call**, aktive **MeetingStage**, kompakter Leerzustand); Zeitklassifizierung (`Past` / `Now` / `Upcoming`) mit Inline-Inspektor und RSVP-Pills ([today-obsidian](specs/today-obsidian/spec.md), [today_slot.rs](../crates/xbabel-app/src/ui_calendar/today_slot.rs))
- [x] **Ungelesene Conversations, Babelfish-Entwürfe & Quick Links** — Rechte Spalte mit Monogramm-Avataren, **Provider**-Micro-Badges, **DraftProposal**-Karte und persistierten **Quick Links** (kontextgefilterte Web-Lesezeichen mit Inline-Formular und `XdgUrlOpener`) ([today-obsidian](specs/today-obsidian/spec.md), [controller/today.rs](../crates/xbabel-app/src/controller/today.rs))
- [x] **Today Wave 2: RSS- & News-Feeds (`NewsFeed` & `NewsItem`)** — RSS-2.0-/Atom-1.0-Parser mit `ETag`/`Last-Modified`, `HubConfig`-Persistenz (im **HubBackup**), SQLite-Lesestatus & 50-Item-Cap pro Feed, kompakte Obsidian-News-Karte in **Today** (Context-/Kategorie-Filter, `Ungelesen | Alle`, `XdgUrlOpener` + Auto-Gelesen, Inline-`+`-Quick-Add), eigener `NewsFeeds`-Bereich in **Settings** sowie blockierungsfreier Start- & 30-Minuten-Background-Sync mit **DiagnosticEvent**-Fehlerisolation ([today-news-feeds](specs/today-news-feeds/spec.md), [news.rs](../crates/xbabel-store/src/news.rs), [today_news.rs](../crates/xbabel-app/src/controller/today_news.rs), [news_sync.rs](../crates/xbabel-app/src/news_sync.rs))

### 3. Kalender & Smart-Join MeetingStage

- [x] **Multi-Source Kalender-Sync** — Gleichzeitige Synchronisation von CalDAV/iCloud, schreibgeschützten ICS-Feeds, Google Calendar (OAuth PKCE) und Outlook/Microsoft-Graph-Kalendern mit Deduplizierung zu **UnifiedEvent**s, **Context**-Farbcodes und Standard-**CalendarSource** pro **Context** ([hub-calendar-stage](specs/hub-calendar-stage/spec.md), [settings-account-sources](specs/settings-account-sources/spec.md), [xbabel-calendar](../crates/xbabel-calendar/src/lib.rs))
- [x] **Kalenderansichten, Konflikterkennung, RSVP & Event-Editor** — Tages-, Wochen- und Monatsansicht, Konfliktmarkierung, Inline-Inspektor mit RSVP-Aktionen sowie Erstellen/Bearbeiten von Terminen auf beschreibbaren **CalendarSource**s ([hub-calendar-stage](specs/hub-calendar-stage/spec.md), [ui_calendar](../crates/xbabel-app/src/ui_calendar/week.rs))
- [x] **Smart-Join MeetingStage & Erinnerungen** — Automatische Plattform-Erkennung (Google Meet, Zoom, Jitsi, Nextcloud Talk, BigBlueButton, Teams) mit eingebetteter, isolierter **MeetingStage** im **Hub** und zeitgesteuerten Erinnerungs-Bannern unter Beachtung der **QuietHours** ([hub-calendar-stage](specs/hub-calendar-stage/spec.md), [work-chats-nextcloud-talk](specs/work-chats-nextcloud-talk/spec.md), [ADR-0003](adr/0003-hybrid-calling-and-meeting-stage.md), [xbabel-stage](../crates/xbabel-stage/src/lib.rs), [ui_stage.rs](../crates/xbabel-app/src/ui_stage.rs))
- [x] **Google-Session erneuern** — Abgelaufener Google-Grant (`invalid_grant`) erscheint als «Anmeldung nötig» mit klarem Satz statt rohem JSON, «Erneut anmelden» öffnet den Browser-Login (gemeinsam mit dem Verbinden) und ersetzt nur das Refresh-Token, und ein nach 7 Tagen oder mehr abgelehnter Grant nennt den OAuth-Status «Testing» als Ursache ([google-session-renewal](specs/google-session-renewal/spec.md), [google_session.rs](../crates/xbabel-app/src/controller/google_session.rs), [google_sign_in.rs](../crates/xbabel-app/src/ui_settings/google_sign_in.rs))
- [x] **Google-Anmeldung aus dem Hinweis** — Gelber Hinweis in der **Account**-Karte und roter Kalender-Hinweis tragen einen Knopf «Erneut anmelden», der Hinweis nennt E-Mail oder **Account**-Namen statt der internen Id, und die Aktionen der Karte brechen unter der Kopfzeile um ([google-sign-in-from-the-notice](specs/google-sign-in-from-the-notice/spec.md), [google_session.rs](../crates/xbabel-app/src/controller/google_session.rs))

### 4. Chats, Gruppen & Channels

- [x] **Getrennte Listen für Chats, Gruppen & Channels** — Drei eigene Rail-Sektionen für Direct/Bot-**Conversation**s, Gruppen/**MeetingChat**s und Teams-Org-**Channel**s mit jeweils eigenem Auswahl- und Filterzustand, Pro-Stream-Darstellung, Tastatur-Triage (`J`/`K`, `Alle | Ungelesen | @Erwähnt`), expliziter *«Antworten als»*-Identitätsleiste, **CodeBlock**-Darstellung und togglebarem **Context Inspector** (`Ctrl+.`) ([chats-groups-channels](specs/chats-groups-channels/spec.md), [hub-obsidian-craft](specs/hub-obsidian-craft/spec.md), [ADR-0029](adr/0029-chats-groups-and-channels-rail.md), [chats.rs](../crates/xbabel-app/src/ui_calendar/chats.rs))
- [x] **Teams Org & Personal Chat (In-Tree Engine & Parität)** — Fensterlose Teams-**Session** ohne Klartext-Tokens auf Disk; Direct-Titel immer vom Gegenüber (mit E-Mail-Anzeige aus `UserProfiles`/CSA), `Du:`/`You:`-Vorschau, serverseitiges Gelesen-Markieren, ältere Nachrichten nachladen, begrenztes **Conversation**-Archiv, Live-**Presence**-Abo & -Refresh, Bearbeiten, Löschen, Reaktionen, Tippen, Lesebestätigungen, Zitat-Antworten, Erwähnungen, Bilder, GIFs, Link-Vorschauen, gecachte Profilfotos, Pins/Stumm/Ausblenden, **ScheduledMessage**s und Personal-Aktualisierung ([teams-chat-calls](specs/teams-chat-calls/spec.md), [teams-page-bridge](specs/teams-page-bridge/spec.md), [teams-session-without-a-window](specs/teams-session-without-a-window/spec.md), [teams-library-provider](specs/teams-library-provider/spec.md), [conversation-list-archive](specs/conversation-list-archive/spec.md), [teams-parity](specs/teams-parity/spec.md), [ADR-0004](adr/0004-multi-account-contexts-and-auth.md), [ADR-0015](adr/0015-teams-session-without-a-window.md), [ADR-0021](adr/0021-in-tree-teams-engine.md), [ADR-0022](adr/0022-bounded-conversation-list-archive.md), [xbabel-teams](../crates/xbabel-teams/src/lib.rs))
- [x] **Chat-Liste wie im Teams-Webclient** — In Teams gelöschte (`clearHistoryTime`), versteckte und leere **Conversation**s (Org: jeder Art) verlassen die Liste auf Org und Personal; der Cache vergisst, was der **Provider** nicht mehr liefert; Chats ohne Aktivität seit 183 Tagen verschwinden, angeheftete bleiben (Org: `properties.favorite` oder Teams-Favoriten-Ordner); Live-Probe `scripts/dev/teams-list-parity.sh` ([conversation-list-web-parity](specs/conversation-list-web-parity/spec.md), [ADR-0033](adr/0033-conversation-list-follows-the-teams-web-window.md), [chat_list.rs](../crates/xbabel-app/src/controller/chats/chat_list.rs))
- [x] **Work Chats — Matrix** — In-Tree-`ChatProvider` auf Basis von `matrix-sdk` mit SQLite-State, E2EE-Fallback-Anzeige, einheitlicher **Conversation**-Liste, Gelesen-Markierung und Klartext-Versand ([work-chats-matrix](specs/work-chats-matrix/spec.md), [ADR-0009](adr/0009-matrix-chat-provider.md), [xbabel-matrix](../crates/xbabel-matrix/src/lib.rs))
- [x] **Work Chats — Slack** — In-Tree-`ChatProvider` über Slack Web API mit OAuth-Loopback-PKCE und Token-Paste, einheitlicher Liste, Gelesen-Markierung und Klartext-Versand ([work-chats-slack](specs/work-chats-slack/spec.md), [ADR-0011](adr/0011-slack-chat-provider.md), [xbabel-slack](../crates/xbabel-slack/src/lib.rs))
- [x] **Work Chats — Nextcloud Talk** — In-Tree-`ChatProvider` über Spreed OCS API mit App-Passwort, einheitlicher Liste, Gelesen-Markierung, Klartext-Versand und polierter **MeetingStage**-Integration ([work-chats-nextcloud-talk](specs/work-chats-nextcloud-talk/spec.md), [ADR-0012](adr/0012-nextcloud-talk-chat-provider.md), [xbabel-talk](../crates/xbabel-talk/src/lib.rs))
- [x] **Out-of-Process IPC Chat Plugin Host** — JSON-RPC/IPC-Host für externe `ChatProvider`-Plugins ausserhalb des Hauptprozesses ([ipc-chat-plugins](specs/ipc-chat-plugins/spec.md), [ADR-0005](adr/0005-provider-contracts-and-ipc-plugins.md), [ADR-0010](adr/0010-ipc-chat-plugin-host.md), [xbabel-plugin](../crates/xbabel-plugin/src/lib.rs))

### 5. Calls, Telefonie & Call Cockpit

- [x] **Live Teams Org 1:1 & Meeting Calls (Wave 1)** — Natives WebRTC-Calling über die In-Tree Teams-Engine (`calling`) mit Kamera, Mikrofon, DeepFilterNet3-Rauschunterdrückung (`Auto`/`Low`/`Off`), Wayland/PipeWire-Bildschirmfreigabe, Signalqualitäts-Telemetrie (RTT/Packet Loss) und **DirectoryPerson**-Suche ([teams-live-1to1-calling](specs/teams-live-1to1-calling/spec.md), [ADR-0019](adr/0019-live-teams-calling-runtime-and-media-seam.md), [org_call.rs](../crates/xbabel-teams/src/org_call.rs))
- [x] **Teams Personal 1:1 Calling & Klingeln (Wave 2 & Wave 3)** — Eingehende und ausgehende native 1:1-**Call**s für Teams-Personal-**Account**s über `teams.live.com`-Signalisierung, Trouter und TURN inkl. Klingeln im **Hub** ([teams-personal-1to1-calling](specs/teams-personal-1to1-calling/spec.md), [teams-personal-1to1-ring](specs/teams-personal-1to1-ring/spec.md), [personal_call.rs](../crates/xbabel-teams/src/personal_call.rs))
- [x] **SIP/VoIP-Softphone, Dialer, SpeedDial & Anrufverlauf** — Natives SIP-Softphone (`rvoip-sip`) mit Registrierung, eingehenden/ausgehenden Sprach-**Call**s, Ringtone-Gate, Loopback-Virtual-Sink-Schutz, gespeicherten **HubCallDevices**, Rufnummern-Dialer, **SpeedDial** und Anrufverlauf ([telephony-focus](specs/telephony-focus/spec.md), [telephony-live](specs/telephony-live/spec.md), [hub-reference-surfaces](specs/hub-reference-surfaces/spec.md), [ADR-0008](adr/0008-sip-softphone-rvoip.md), [xbabel-sip](../crates/xbabel-sip/src/lib.rs))
- [x] **Call Cockpit Obsidian UI & In-Call Companion Widgets** — Einzelner 36px-Call-Header mit Banner-Deduplizierung, schwebendes Obsidian-Glass-Control-Dock (Mikrofon/Audio, Kamera, Screen-Share, Auflegen), Monogramm-Avatare, Live-Share-Badge, smarter Kamera-Streifen sowie andockbare/verschiebbare Companion-Widgets (**In-Call-Chat**, **Kalender**, **Mails**) mit Mini-Dock-Icons ([call-cockpit-obsidian](specs/call-cockpit-obsidian/spec.md), [ui_call_cockpit](../crates/xbabel-app/src/ui_call_cockpit/mod.rs))
- [x] **Desktop Call Devices & DeviceCheck** — Linux-Geräteliste (Mikrofone, Lautsprecher, Kameras) ohne verbundenen **Account** unter Ausblendung von Output-Monitoren; sofortige Speicherung als **HubCallDevices** sowie lokaler **DeviceCheck** direkt in **Settings** (auch neben einem **Call** sauber entkoppelt) ([settings-hub-call-devices](specs/settings-hub-call-devices/spec.md), [desktop-call-devices](specs/desktop-call-devices/spec.md), [ADR-0029](adr/0029-computer-lists-call-devices.md), [computer_call_devices.rs](../crates/xbabel-app/src/computer_call_devices.rs))
- [x] **Linux Globale Hotkeys (XDG Desktop Portal)** — Systemweite Tastaturkürzel über das Linux Desktop Portal (u. a. Stummschalten, Auflegen, Fokus) mit sicherem Start bei fehlendem Portal ([telephony-focus](specs/telephony-focus/spec.md), [telephony-live](specs/telephony-live/spec.md), [ADR-0024](adr/0024-linux-global-shortcuts-portal.md), [linux_hotkeys.rs](../crates/xbabel-app/src/linux_hotkeys.rs))

### 6. Personen, Adressbücher & Mail-on-Participant

- [x] **Person-zentrierte Mail-Historie** — Synchronisation von **MailMessage**s aus Microsoft Graph, Gmail und IMAP-**MailSource**s, verknüpft mit der jeweiligen **Person** und direkt aus der **Person**-Ansicht oder dem Call-Companion abrufbar — bewusst ohne globalen E-Mail-Posteingang ([person-mail](specs/person-mail/spec.md), [ADR-0007](adr/0007-person-centric-mail-history.md), [xbabel-mail](../crates/xbabel-mail/src/lib.rs))
- [x] **Sektion Personen, Adressbuch-Sync & explizite Schreibvorgänge** — Eigene Rail-Sektion **Personen** mit zusammengeführten **Person**s aus Microsoft Graph, Google People und CardDAV (**AddressBookSource**), gemeinsamer Live-**DirectoryPerson**-Suche, lokalem Speichern, Starten von 1:1-**Conversation** oder **Call** sowie explizitem Erstellen/Bearbeiten/Löschen auf ausgewählten **AddressBookSource**s ohne stillen Hintergrund-Abgleich ([people](specs/people/spec.md), [ADR-0028](adr/0028-explicit-address-book-writes.md), [ui_people.rs](../crates/xbabel-app/src/ui_people.rs), [carddav.rs](../crates/xbabel-mail/src/carddav.rs))

### 7. Babelfish (Draft-Only MCP & Opt-In Local LLM)

- [x] **Draft-Only MCP-Server & Entwürfe-Sektion** — Headless Stdio-MCP-Server für lokale KI-Assistenten, strikt begrenzt auf Lesen und das Erzeugen von **DraftProposal**s (`ChatReply`, `CalendarCreate`, `CalendarUpdate`) mit expliziter menschlicher Übernahme (Prefill in Composer/Event-Editor) — niemals autonomes Senden oder Anrufen ([babelfish-draft-mcp](specs/babelfish-draft-mcp/spec.md), [ADR-0013](adr/0013-babelfish-draft-only-mcp.md), [xbabel-babelfish](../crates/xbabel-babelfish/src/mcp.rs), [ui_drafts.rs](../crates/xbabel-app/src/ui_drafts.rs))
- [x] **Opt-In Local LLM (Ollama) für Übersetzung & Zusammenfassung** — Zuschaltbare lokale LLM-Anbindung (Ollama HTTP) in **Settings** für In-Hub-Übersetzungen und Zusammenfassungen als **DraftProposal** ([babelfish-draft-mcp](specs/babelfish-draft-mcp/spec.md), [babelfish.rs](../crates/xbabel-app/src/babelfish.rs))

### 8. Settings Studio, Accounts, Text Size, Security & Diagnostics

- [x] **Settings Studio & Account-Lebenszyklus** — Zweispaltiges **Settings**-Studio für alle **Account**s (verbinden, umbenennen, neu authentifizieren, trennen), Quellen-Verwaltung (einzelne **CalendarSource**s, **MailSource**s und **AddressBookSource**s umschalten, färben, Standardkalender setzen), **QuietHours** pro **Context**, **InterfaceLanguage** (`Deutsch CH` / `English`) und **HubTextSize** (Standard / grösser) ([hub-settings](specs/hub-settings/spec.md), [settings-studio](specs/settings-studio/spec.md), [settings-account-lifecycle](specs/settings-account-lifecycle/spec.md), [settings-account-sources](specs/settings-account-sources/spec.md), [settings-hub-text-size](specs/settings-hub-text-size/spec.md), [ui_settings](../crates/xbabel-app/src/ui_settings/mod.rs))
- [x] **Passphrase-versiegeltes HubBackup** — Benanntes, mit Argon2 + AES-GCM passphrase-versiegeltes Backup von Hub-Konfiguration, Secrets und Teams-**Session**-Profilen (ohne Kalender-, Mail-, Chat- oder **DraftProposal**-Verlauf); Live-Secrets bleiben im OS-Keyring ([hub-settings](specs/hub-settings/spec.md), [ADR-0016](adr/0016-passphrase-sealed-hub-backup.md), [hub_backup.rs](../crates/xbabel-app/src/controller/hub_backup.rs))
- [x] **Lokales DiagnosticEvent-Logging** — Strukturierte, geheimnisfreie Entwickler-Ereignisse mit rotierender Log-Datei, stderr-Ausgabe, Panic-Hook und Teams-Log-Anbindung ([hub-diagnostic-event](specs/hub-diagnostic-event/spec.md), [ADR-0019](adr/0019-hub-diagnostic-event.md), [diagnostics.rs](../crates/xbabel-core/src/diagnostics.rs))

### 9. Architektur & In-Tree Engine

- [x] **Netzwerkarbeit verlässt den UI-Takt** — Graph-Token-Lesen, Session-Zustandsabfrage und der Org-Archivgang laufen im Hintergrund statt im Sekundentakt; das Token geht nur bei Änderung in den Keyring, die Archiv-Nachprüfung läuft höchstens alle fünf Minuten, Slack sortiert ohne HTTP; Zeichnen p95 von 10,9 auf 7,0 ms, keine wiederkehrenden Hänger mehr ([network-off-the-hub-tick](specs/network-off-the-hub-tick/spec.md), [ADR-0033](adr/0033-conversation-list-follows-the-teams-web-window.md))
- [x] **Netzwerkarbeit verlässt die UI-Rückrufe** — Mail- und Adressbuch-Sync holen im Hintergrund neben dem Kalender, die eigene Org-**Presence** wird nach dem Anhängen im Hintergrund gelesen, die Tray-**Presence**-Wahl veröffentlicht im Hintergrund, die Token-Erneuerung nach einem Outlook-Fehler ebenso; der Kalender-Sync schreibt seine Termine in einer Transaktion (vorher bis 1,7 s für 400 Termine) und aktualisiert den Suchindex ohne Tabellen-Scan; keine Hänger über 100 ms mehr ab der ersten Sekunde, auch bei «Jetzt synchronisieren» ([network-off-the-ui-callbacks](specs/network-off-the-ui-callbacks/spec.md))
- [x] **In-Tree Teams Engine (Self-Contained)** — Vollständig ins Repository übernommene Teams-Bibliotheken (`session`, `chatsvc`, `calling`) unter `vendor/teams-engine/` ohne externe Pfadabhängigkeiten ([teams-engine-in-tree](specs/teams-engine-in-tree/spec.md), [ADR-0021](adr/0021-in-tree-teams-engine.md))
- [x] **Five Hub Modules** — Klare Zustands-Eigentümerschaft in fünf Modulen (einheitliches **Call**-Ende inkl. **MeetingStage**-Zusammenspiel, konsolidierte Personensuche, Adressbuch-Schreibpfade, **ChatProvider**-Listenantworten) ([hub-modules](specs/hub-modules/spec.md), [ADR-0030](adr/0030-five-hub-modules-own-their-state.md))

---

## In Arbeit / Teilweise umgesetzt

**Aktive Specs, Tickets & Branches:** Auf `main` sind alle 44 Spezifikationen (264 Tickets) abgeschlossen. Laufende Arbeit liegt auf den Branches im Status-Dashboard.

- [ ] `[P2]` **Nacharbeiten zur Reaktionsfähigkeit** — sieben Review-Befunde aufräumen, «Settings» unter 16 ms pro Frame zeichnen (heute etwa 18 ms), Termin-Suche robust gegen `VACUUM`, Guardrails-Läufe ohne geteilte Temp-Dateien ([review-follow-ups](specs/review-follow-ups/spec.md))

Die folgenden Bereiche sind im **Hub** bereits mit Fundament/Regelwerk umgesetzt, haben aber laut Specs/ADRs noch eine explizit offene zweite Ausbaustufe:

- [ ] `[P2]` **Presence-Publikation für weitere Provider** — Teams Org publiziert ([presence-publication](specs/presence-publication/spec.md)); Teams Personal (Consumer-Endpunkt unerforscht), Slack, Matrix, Nextcloud Talk und SIP bleiben übersprungen, wie ADR-0027 es erlaubt ([ADR-0027](adr/0027-one-presence-choice-for-publishing-accounts.md))
- [ ] `[P2]` **Teams Personal Vollparität** — Personal 1:1 Audio-**Call**s, Klingeln, CSA-Chat, **Presence** und erforschte CSA-Aktionen funktionieren; noch offen sind Personal-Gruppen-**Call**s, geplante Personal-Meetings als nativer **Call** (bleiben bis Capture auf **MeetingStage**), Screen-Share als Abschlusskriterium, mehrseitiges Personal-Archiv sowie noch nicht erforschte Personal-Endpunkte ([teams-personal-1to1-calling](specs/teams-personal-1to1-calling/spec.md), [teams-personal-1to1-ring](specs/teams-personal-1to1-ring/spec.md), [conversation-list-archive](specs/conversation-list-archive/spec.md), [teams-parity](specs/teams-parity/spec.md))
- [ ] `[P3]` **Plattform-Parität (Windows & macOS)** — Die Linux-Implementierung (StatusNotifier-Tray, XDG Global Shortcuts Portal, Linux Desktop Call Devices) ist vollständig; Windows- und macOS-Gegenstücke stehen noch aus ([telephony-live](specs/telephony-live/spec.md), [tray-window](specs/tray-window/spec.md), [desktop-call-devices](specs/desktop-call-devices/spec.md), [ADR-0002](adr/0002-rust-gpui-greenfield-and-linux-first.md))

---

## Geplant / Noch zu machen (Out-of-Scope-Wellen & bekannte Lücken aus Specs/ADRs)

### Teams & Native Calling
- [ ] `[P2]` **Linux Computer-Audio-Freigabe (`SetShareSound`)** — Bildschirmfreigabe mit Systemton unter Linux erst nach Per-App-Ausschluss gegen Eigen-Echo über PipeWire/PulseAudio ([teams-live-1to1-calling](specs/teams-live-1to1-calling/spec.md), [ADR-0019](adr/0019-live-teams-calling-runtime-and-media-seam.md))
- [ ] `[P2]` **Hintergrund-Unschärfe (`BlurStage`) & virtuelle Hintergründe** — Kamera-Hintergrundverarbeitung im nativen Teams-Calling-Pfad ([teams-live-1to1-calling](specs/teams-live-1to1-calling/spec.md), [ADR-0019](adr/0019-live-teams-calling-runtime-and-media-seam.md))
- [ ] `[P2]` **Mid-Call TURN-Refresh & Reconnect** — Robuste Wiederverbindung und TURN-Erneuerung bei langen **Call**s über einen einzelnen Grant hinaus ([teams-personal-1to1-calling](specs/teams-personal-1to1-calling/spec.md), [teams-personal-1to1-ring](specs/teams-personal-1to1-ring/spec.md))
- [ ] `[P3]` **Teams-Meeting-Zusatzfunktionen** — Breakout-Rooms, Whiteboards, Polls, Live-Captions/Transkripte und PSTN-Dialpad ([teams-live-1to1-calling](specs/teams-live-1to1-calling/spec.md))
- [ ] `[P2]` **Echtzeit-Geräteüberwachung (Hotplug Watch)** — Automatisches Aktualisieren der **HubCallDevices**-Liste beim An-/Abstecken unter Linux ohne manuelles «Geräte aktualisieren» ([desktop-call-devices](specs/desktop-call-devices/spec.md), [ADR-0019](adr/0019-live-teams-calling-runtime-and-media-seam.md))
- [x] `[P2]` **Jitsi als nativer Call** — Smart-Join und eingefügter Link treten Jitsi-Meetings als Gast nativ bei (Audio, Video, **Participant**s, **MeetingChat**), mit automatischem Rückfall auf die **MeetingStage** bei Lobby, E2EE oder Ablehnung ([jitsi-native-call](specs/jitsi-native-call/spec.md), [ADR-0034](adr/0034-jitsi-meeting-as-native-call.md))

### SIP / Telefonie
- [ ] `[P2]` **SIP-Sicherheit & NAT-Traversal (TLS / `sips:` / TURN)** — Verschlüsselte SIP-Signalisierung und TURN-Relay für den Softphone-Pfad ([telephony-focus](specs/telephony-focus/spec.md), [telephony-live](specs/telephony-live/spec.md))
- [ ] `[P3]` **Erweiterte Telefonie-Funktionen** — Halten (Hold), Makeln/Transfer, Call Park, Klingelton-Auswahl und optionale PBX-/BLF-Funktionen ([telephony-focus](specs/telephony-focus/spec.md), [telephony-live](specs/telephony-live/spec.md))

### Chat-Provider-Parität & Suche
- [x] `[P1]` **Befehlspalette: Chats, Kanäle und Personen** — `Ctrl+K` findet gecachte **Conversation**s, Teams-Org-**Channel**s und **Person**s und öffnet die bestehende Zeile ([command-palette-search](specs/command-palette-search/spec.md))
- [ ] `[P2]` **Matrix-Tiefe** — Reaktionen, Bearbeiten, Antworten, Datei-Uploads, Spaces-Navigation, Passwort-/OIDC-Login und Element Call ([work-chats-matrix](specs/work-chats-matrix/spec.md))
- [ ] `[P2]` **Slack-Tiefe** — Öffentliche Channels, Socket Mode (Echtzeit-Push), Antworten, Dateien, Reaktionen und Huddles ([work-chats-slack](specs/work-chats-slack/spec.md))
- [ ] `[P2]` **Nextcloud-Talk-Tiefe** — Dateien, Reaktionen, Bearbeiten, OIDC-/Loopback-Login und natives Talk-VoIP ([work-chats-nextcloud-talk](specs/work-chats-nextcloud-talk/spec.md))

### UI, Themes, Layout & Settings
- [x] `[P1]` **Obsidian-Craft-Feinschliff für restliche Haupt-Screens** — Personen, Kalender, Chats/Gruppen/Kanäle und Settings auf **Today**-/Cockpit-Niveau ([obsidian-remaining-screens](specs/obsidian-remaining-screens/spec.md))
- [ ] `[P2]` **Echte Profilbilder (Welle 2: Matrix, Slack, Nextcloud Talk)** — Weitere Provider (`mxc://`, Slack `image_72`/Team-Icons, OCS-Avatare) an die bestehende `AvatarCache`-Pipeline anbinden ([avatars-and-channel-logos](specs/avatars-and-channel-logos/spec.md))
- [ ] `[P3]` **Light Theme** — Helles Theme auf denselben semantischen Obsidian-Craft-Token-Rollen ([hub-obsidian-craft](specs/hub-obsidian-craft/spec.md), [ADR-0025](adr/0025-obsidian-craft-surface-system.md))
- [ ] `[P2]` **Layout Phase 2** — Benutzer-ziehbare Panel-Splitter, Kalender-Wochen/Monats-Spalten-Floors, DPI-/Fractional-Scaling-Feinschliff ([hub-shell-layout](specs/hub-shell-layout/spec.md), [column-scroll-contract](specs/column-scroll-contract/spec.md))
- [ ] `[P2]` **Presence-Steuerung im Hub selbst** — Fallback-Steuerung im Hauptfenster, falls kein System-Tray-Dienst läuft ([tray-window](specs/tray-window/spec.md))
- [ ] `[P3]` **Erweiterte Hub-Einstellungen** — Autostart, konfigurierbares Sync-Intervall, Zeitzonen-Wahl und feingranulare Benachrichtigungstöne pro **Account** ([settings-account-lifecycle](specs/settings-account-lifecycle/spec.md), [settings-hub-call-devices](specs/settings-hub-call-devices/spec.md))
- [ ] `[P3]` **Erweiterte IPC-Plugin-Schnittstellen** — Optionale Out-of-Process-Plugins auch für **Call**, Kalender und **Presence** neben `ChatProvider` ([ipc-chat-plugins](specs/ipc-chat-plugins/spec.md))

### Notizen & Wissensablage (Meeting-Notizen)
- [ ] `[P2]` **Meeting-Notizen mit externen Notiz-Tools** — Während eines **Call**s oder einer **MeetingStage** direkt aus dem **Hub** Notizen schreiben und in ein angebundenes Notiz-Tool ablegen: Obsidian (lokaler Vault, Markdown-Datei pro Termin), Nextcloud (Notes-App / WebDAV), weitere Notiz-Apps (z. B. Joplin, Logseq, Standard-Markdown-Ordner). Notiz wird mit dem **UnifiedEvent** und den **Participant**s verknüpft (Titel, Datum, **Participant**s als Frontmatter/Vorlage) und ist später aus Kalender, **Today** und **Person** wieder auffindbar. Noch ohne Spec/ADR — vor Umsetzung `/grill-with-docs` → `/to-spec`.

### Bewusster Anti-Scope (nicht geplant)

Gemäss [ADR-0001](adr/0001-product-scope-and-anti-scope.md) und [ADR-0013](adr/0013-babelfish-draft-only-mcp.md) schliesst xbabel bewusst aus:
- Vollständiger E-Mail-Client (globaler Posteingang, Ordnerbaum, Verfassen/Senden) — **MailMessage**s bleiben personenzentriert ([ADR-0007](adr/0007-person-centric-mail-history.md))
- Consumer-Messenger und Social/Gaming-Netzwerke (WhatsApp, Telegram, Signal, iMessage, Discord)
- Autonomes Senden von Nachrichten oder selbstständiges Auslösen von **Call**s durch **Babelfish** (bleibt strikt Draft-Only)

---

## Wunschliste / Neue Ideen (Backlog)

<!-- Eigene Ideen, Wünsche oder neue Feature-Anforderungen hier als Checkbox ergänzen: -->
- [ ] *(Noch leer — hier eigene Punkte eintragen)*
