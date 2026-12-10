# Release und Arch-Paket

GitHub (`d0dg3r/xbabel`) bleibt die Quelle für Code, Tags und Releases. Gebaut wird aber **nicht** auf GitHub, denn das Repo ist privat und jede Runner-Minute kostet dort Geld. Den Build übernimmt der Forgejo-Runner: [.forgejo/workflows/release.yml](../../.forgejo/workflows/release.yml) baut das Arch-Paket und lädt es ins GitHub-Release.

```
git push origin v0.2.0
   → Forgejo-Workflow «release» (alle 15 min, bei Tag-Push oder manuell)
   → Container archlinux:base-devel: makepkg mit packaging/arch/PKGBUILD
   → GitHub-Release v0.2.0: xbabel-0.2.0-1-x86_64.pkg.tar.zst + SHA256SUMS
```

## Release schneiden

1. In `Cargo.toml` unter `[workspace.package]` die `version` anheben, zum Beispiel auf `0.2.0`, und auf `main` mergen. Der Workflow bricht ab, wenn Tag und Cargo-Version nicht übereinstimmen.
2. Tag setzen und nach GitHub pushen:
   ```bash
   git tag -a v0.2.0 -m "xbabel 0.2.0"
   git push origin v0.2.0
   ```
3. Spätestens nach 15 Minuten startet der Lauf. Sofort geht es über Forgejo → Actions → **release** → *Run workflow*, optional mit dem Tag als Eingabe.

Der Workflow baut immer den **neuesten** `v*`-Tag, der noch kein `.pkg.tar.zst` im Release hat. Ein älterer Tag lässt sich mit *Run workflow* und dem Tag als Eingabe nachbauen. Hat das Release schon ein Paket, endet der Lauf nach wenigen Sekunden.

## Installieren

```bash
gh release download v0.2.0 --repo d0dg3r/xbabel --pattern '*.pkg.tar.zst' --pattern SHA256SUMS
sha256sum -c SHA256SUMS
sudo pacman -U xbabel-0.2.0-1-x86_64.pkg.tar.zst
```

Das Repo ist privat, deshalb können nur Leute mit Zugriff auf das Repo das Release herunterladen.

Lokal ohne Release, aus dem aktuellen Checkout:

```bash
cd packaging/arch && makepkg -si
```

## Einmalig einrichten

1. **GitHub-Token:** Einen fine-grained Personal Access Token anlegen, nur für das Repository `d0dg3r/xbabel`, mit der Berechtigung *Contents: Read and write*. Damit klont der Workflow den Tag und legt das Release an.
2. **Forgejo-Secret:** Im Repo `<forgejo>/<owner>/xbabel` (Host und Besitzer setzt der Betreiber für seine eigene Forgejo-Instanz ein) unter Einstellungen → Actions → Secrets das Secret `GH_RELEASE_TOKEN` mit diesem Token anlegen.
3. **Actions im Forgejo-Repo:** Actions müssen aktiv sein, und `release.yml` muss auf dem Default-Branch des Forgejo-Repos liegen, sonst laufen `schedule` und *Run workflow* nicht.
4. **Runner:** Er braucht das Label `ubuntu-latest` mit Docker. Der Job läuft im Container `archlinux:base-devel`. Ein Release-Build mit WebRTC und GPUI braucht einige GB Platz und lädt beim Bauen das vorgebaute libwebrtc herunter.

## Historie für das öffentliche Repository umschreiben

Vor der Veröffentlichung wird die Historie von `main` umgeschrieben ([ADR-0037](../adr/0037-public-release-with-rewritten-history.md)). Das macht [scripts/dev/public-release/rewrite-history.sh](../../scripts/dev/public-release/rewrite-history.sh).

**Abhängigkeit:** `git-filter-repo` muss installiert sein (Arch: `sudo pacman -S git-filter-repo`). Fehlt es, bricht das Skript mit einer Zeile ab.

```bash
scripts/dev/public-release/rewrite-history.sh \
  ~/.config/xbabel-release/replacements.txt . ../xbabel-public.git
```

- Die Ersetzungsliste (Format von `git filter-repo --replace-text`) liegt ausserhalb des Repos. Liegt sie im Quell-Repository, bricht das Skript ab. Ihr Inhalt gehört nie in ein Ticket, einen Commit oder einen Chat.
- Das Skript legt im Zielverzeichnis einen frischen Bare-Klon an, nur mit `main` und ohne Tags. Der Checkout und das Quell-Repository bleiben unverändert.
- Ersetzt werden Dateiinhalte und Commit-Nachrichten. Jeder Autor und Committer wird zu `d0dg3r <5613114+d0dg3r@users.noreply.github.com>`.
- Am Ende sucht das Skript jede linke Seite der Liste in der neuen Historie. Bleibt eine übrig, meldet es nur die Zeilennummer der Liste und endet mit einem Fehler.
- Gepusht wird nicht. Der Test dazu: `scripts/dev/public-release/test-rewrite-history.sh` (Wegwerf-Repository, erfundene Adressen).

## Was nicht auf GitHub läuft

GitHub hat für Releases keinen Workflow. Die bestehende `.github/workflows/quality.yml` bleibt unverändert und läuft weiter für Pull Requests.
