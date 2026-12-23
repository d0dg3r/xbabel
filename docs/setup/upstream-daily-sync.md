# Täglicher Upstream-Sync

Der User-Timer schreibt einmal am Tag Inventar und Briefing der Upstream-Bibliothek `main`, inklusive Browser-Anmeldung, Call-UI und Chat-UI. Er macht einen **briefing only**-Lauf: kein Cherry-Pick, kein Pull Request, kein Ledger-Eintrag.

Zeitzone: `Europe/Zurich`. Uhrzeit: 07:30.

## Installieren

Aus dem xbabel-Checkout:

```bash
mkdir -p ~/.config/systemd/user
cp scripts/systemd/xbabel-upstream-sync.service scripts/systemd/xbabel-upstream-sync.timer ~/.config/systemd/user/
systemctl --user daemon-reload
systemctl --user enable --now xbabel-upstream-sync.timer
```

Die Unit erwartet das Checkout unter `~/Development/example-org/xbabel`. Liegt es woanders, `WorkingDirectory` und `ExecStart` in der Service-Unit anpassen.

## Briefing lesen

```bash
./scripts/upstream-daily-sync.sh
less "${XDG_STATE_HOME:-$HOME/.local/state}/xbabel/upstream-sync/briefing.md"
```

Cherry-Pick erst nach einem Ja. Ablauf: Skill `upstream-daily-sync`.
