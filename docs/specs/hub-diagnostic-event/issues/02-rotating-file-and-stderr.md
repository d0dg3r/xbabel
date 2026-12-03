# 02: Rotierende Datei und stderr

**What to build:** Ein Entwickler lässt den Strom in ein Verzeichnis installieren und findet `diagnostics.log` neben dem Ort, den er übergeben hat. Fehlt das Verzeichnis, wird es angelegt. Die Datei überlebt eine zweite Installation im selben Verzeichnis. Jede angelegte Datei ist nur für den Benutzer les- und schreibbar. Es bleiben höchstens fünf Dateien zu je 1 MB; die neueste Zeile liegt in der aktuellen Datei. Hängt ein Terminal, erscheint dieselbe behaltene Zeile auf stderr. Ohne Terminal bleibt sie in der Datei. Lässt sich die Datei nicht anlegen, gelingt die Installation trotzdem, eine Meldung geht einmal nach stderr, und weitere behaltene Zeilen dieses Laufs gehen auch dorthin. Die Stufe aus Ticket 01 gilt für die Datei mit.

**Blocked by:** 01: Geheimnisfreie Zeile im Test-Auffang

**Touches:** crates/xbabel-core/src/diagnostics.rs

**Status:** ready-for-agent

- [ ] Diagnostics-Modul: die Installation in ein übergebenes Verzeichnis erzeugt dort `diagnostics.log`.
- [ ] Diagnostics-Modul: ein fehlendes Verzeichnis wird angelegt.
- [ ] Diagnostics-Modul: eine zweite Installation im selben Verzeichnis behält die frühere Zeile.
- [ ] Diagnostics-Modul: angelegte Dateien sind nur für den Besitzer les- und schreibbar.
- [ ] Diagnostics-Modul: die Rotation behält höchstens fünf Dateien zu je 1 MB, und die neueste Zeile liegt in der aktuellen Datei.
- [ ] Diagnostics-Modul: mit Terminal geht die behaltene Zeile zusätzlich nach stderr.
- [ ] Diagnostics-Modul: ohne Terminal bleibt die behaltene Zeile in der Datei.
- [ ] Diagnostics-Modul: schlägt das Anlegen fehl, gelingt die Installation trotzdem, eine Meldung geht einmal nach stderr, und spätere behaltene Zeilen dieses Laufs auch.
