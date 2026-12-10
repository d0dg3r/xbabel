# Frame-Budget

Misst, wie lange der **Hub** pro Frame braucht, je **HubSection**. Nimm es, wenn die App sich zäh anfühlt, bevor du eine Ursache vermutest, und danach, um einen Fix zu belegen.

```bash
./scripts/dev/frame-budget.sh            # 3 s pro Bereich, 2 Runden; Exit 0 grün, 1 rot, 2 keine Frames
./scripts/dev/frame-budget.sh 3 5        # 5 Runden, für Muster, die sich wiederholen
FRAME_LOG=/tmp/frames.log ./scripts/dev/frame-budget.sh   # Rohlog behalten
```

Das Skript baut `xbabel-app` (Dev-Profil), startet es mit `XBABEL_FRAME_PROBE` und GPUIs `ZED_MEASUREMENTS`, lässt es jeden Bereich zeigen und beendet es samt Teams-Fenstern. Es läuft gegen deine echte Konfiguration und deine **Account**s, wie ein normaler Start.

## Was die Spalten heißen

- **draw**: GPUIs Frame-Dauer, also `render`, Layout und Paint. Zu hoch heißt: der Element-Baum oder `render` ist teuer.
- **gap**: Zeit zwischen zwei Frames minus draw. Der Probe fordert jeden Frame neu an, also ist gap Arbeit auf dem UI-Thread außerhalb des Zeichnens (Tick, eingespielte Sync-Ergebnisse) plus Warten auf vsync. Ein gap über 100 ms ist ein **Hänger**: die App reagiert in der Zeit nicht.
- **worst frames**: die größten gaps mit Zeitpunkt seit dem ersten Frame. Ein Muster in den Zeitpunkten (etwa alle 15 Ticks) zeigt auf den Tick in [`hub_tick.rs`](../../crates/xbabel-app/src/hub_tick.rs).

Rot ist: draw p95 über `FRAME_BUDGET_MS` (16) oder ein gap über `FRAME_STALL_MS` (100).

## Einen Hänger zuordnen

Zeitmessungen mit eigenem Präfix (`[DEBUG-xyz]`) um die Verdächtigen setzen und mit `FRAME_LOG` laufen lassen. Die Zeilen landen im selben stderr-Strom wie `xbabel-frame-probe`, ihre Lage zwischen zwei Probe-Zeilen zeigt den Frame. Vor dem Commit per `grep` entfernen.

## Start bis erster Frame

Misst, wie lange der **Hub** vom Prozessstart bis zu seinem ersten Frame braucht. Ein Start, der auf etwas wartet (etwa auf einen Teams-**Session**-Start), zeigt sich hier, bevor das erste Fenster gezeichnet wird.

```bash
./scripts/dev/first-frame.sh vorher  <pfad/xbabel-app des alten Stands>
./scripts/dev/first-frame.sh nachher <pfad/xbabel-app des neuen Stands> 5   # 5 Läufe
```

Das Skript startet die App mit `XBABEL_FRAME_PROBE`, misst bis zur ersten `xbabel-frame-probe`-Zeile, beendet die App samt Teams-Chromium und wartet 5 s vor dem nächsten Lauf. Läuft schon eine `xbabel-app`, bricht es ab: zwei Instanzen teilen sich die Teams-Profile. Den alten Stand baust du in einem `git worktree add --detach <sha>`; nimm den Pfad aus `target-shared/<branch>/debug/`, solange der Branch existiert, denn `worktree-prep.sh` räumt Verzeichnisse gemergter Branches weg.

Referenz (`teams-session-start-off-the-ui`, zwei Teams-**Account**s): vorher 1,3–1,7 s, nachher 0,31 s.

## Grenzen

- Last auf der Maschine (ein paralleler `cargo`-Build) verschiebt draw um ein Vielfaches. Vergleiche nur Läufe unter ähnlicher Last (`cat /proc/loadavg`).
- Der Probe wechselt den Bereich selbst; Hover, Tippen und Scrollen misst er nicht.
