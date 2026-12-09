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

## Grenzen

- Last auf der Maschine (ein paralleler `cargo`-Build) verschiebt draw um ein Vielfaches. Vergleiche nur Läufe unter ähnlicher Last (`cat /proc/loadavg`).
- Der Probe wechselt den Bereich selbst; Hover, Tippen und Scrollen misst er nicht.
