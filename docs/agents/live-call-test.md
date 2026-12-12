# Live-Testanruf (offen)

Der Live-Test eines Teams-Org-**Call**s nach den Call-Fixes vom 2026-12-11 steht noch aus. Der erste Versuch fand einen Stopp der Signalisierung: Danach lässt sich der **Call** nicht mehr beenden. Erst den Stopp nachstellen und in Tickets fassen, dann die Checkliste fahren.

## Aufbau

Die Gegenseite ist ein zweites Konto des Owners auf dem Handy. Dieses Konto kann das Org-**Account** nicht direkt anrufen, nur das Teams-Personal-**Account**.

1. Mit dem Org-Konto im Teams-Webclient «Meet now» starten und den Meeting-Link kopieren.
2. Den Link in xbabel unter Calls einfügen (nativer Org-Join).
3. Das Handy tritt über den Link bei und landet in der Lobby.
4. Zulassen geht nur über den Teams-Webclient, oder in den Meeting-Optionen die Lobby für alle umgehen lassen. Die Engine kennt `CallCommand::Admit`/`AdmitAll`, der Hub bietet beides nicht an.

## Checkliste (noch nichts belegt)

1. Ich teile den Bildschirm, das Handy sieht ihn (Regressionsrisiko der Bildschirm-Zeile in `sdp.rs`).
2. Das Handy teilt zuerst, das Bild kommt an (etwa 5–7 s).
3. Das Handy teilt schon, wenn xbabel beitritt.
4. Chat im **Call** unter dem geteilten Bildschirm: Eingabezeile sichtbar, folgt der neuesten Nachricht.
5. Die eigene Nachricht erscheint einmal (Echo-Fix 09ea09548).
6. Beenden über das Tray legt auf.
7. Dazu die Handmessung aus call-frame-budget 06: Teams Org mit Video und ein Jitsi-**Call**.

## Erster Versuch, 2026-12-11

Mit dem installierten Paket. Der bereinigte Mitschnitt liegt nur auf dem Rechner des Owners, nicht im Repo.

- Der Teams-Webclient (gleiches Org-Konto) trat bei, um das Handy zuzulassen, und ging wieder. Danach verarbeitete xbabel keine Signalisierung mehr: kein `rosterUpdate`, Stummschaltung und Kamera des Handys kamen nie an, also wurde kein Video angefordert, und **Auflegen tat nichts**. Der Ton des Handys kam an. Beenden über das Tray beendete den Prozess nach etwa 18 s, ohne Auflegen im Log. Es blieb kein verwaister Teams-Chromium zurück.
- Ein per Link betretenes Meeting zeigt «No chat Conversation for this Call».
- Ein Teilnehmer in der Lobby erscheint als normaler Chip; nichts kennzeichnet die Lobby.
- Davor blieb ein Teams-Personal-**Call** bei «Call dialing» 00:00 ohne Chat stehen; nicht untersucht.

## Den Stopp nachstellen

- Dasselbe Konto tritt auf einem zweiten Endpunkt bei und geht wieder.
- Das installierte Paket hat keine Symbole (gdb zeigt nur `???`). Nimm einen Debug-Build (`target-shared/<branch>/debug/xbabel-app`) mit `CALLING_TRACE=1 ZED_MEASUREMENTS=1`, die Ausgabe mit awk mit Zeitstempeln versehen und in ein Temp-Verzeichnis schreiben.
- Sonden: Branch `debug/call-signaling-stop`, Datei `debug/c4s1-probes.patch` (`git apply`, mit `git apply -R` wieder heraus). Sie bringen `org_call.rs` und `controller/call.rs` über ihre Längengrenzen, deshalb liegen sie als Patch dort. Den Branch nie mergen.

## Ältere offene Punkte

- Bildschirmfreigabe kommt spät an (etwa 7,4 s, im Teams-Webclient 4,6 s; der Webclient bietet AV1 zuerst an).
- `updateMediaDescriptions` der Kamera geht nach der ersten Eskalation mit HTTP 406 verloren.
- Das Auflegen beim Beenden greift nicht bei kill oder Abmelden.
- SIGTERM lässt headless Teams-Chromium-Prozesse verwaist zurück.
