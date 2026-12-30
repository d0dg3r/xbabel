# Release und Arch-Paket

Ein Tag `v*` auf GitHub (`d0dg3r/xbabel`) startet [.github/workflows/release.yml](../../.github/workflows/release.yml). Der Workflow baut das Arch-Paket im Container `archlinux:base-devel` mit [packaging/arch/PKGBUILD](../../packaging/arch/PKGBUILD) und lädt es ins GitHub-Release.

```text
git push origin v0.2.0
   → GitHub-Workflow «release»
   → Container archlinux:base-devel: makepkg
   → GitHub-Release v0.2.0: xbabel-0.2.0-1-x86_64.pkg.tar.zst + SHA256SUMS
```

Gebaut wird auf GitHub, weil der Forgejo-Spiegel ein Pull-Mirror ohne Actions ist.

**Stand 2026-12-30:** Der Umzug ist erledigt, das Repository ist öffentlich und GitHub Actions läuft. Ein Tag `v*` baut das Arch-Paket.

## Release schneiden

1. In `Cargo.toml` unter `[workspace.package]` die `version` anheben, zum Beispiel auf `0.2.0`, und auf `main` mergen. Der Workflow bricht ab, wenn Tag und Cargo-Version nicht übereinstimmen.
2. Tag setzen und pushen:

   ```bash
   git tag -a v0.2.0 -m "xbabel 0.2.0"
   git push origin v0.2.0
   ```

3. Den Lauf unter GitHub → Actions → **release** verfolgen.

Ein Tag-Push baut sofort und ohne Tests. Mit Tests baust du so; das Paket entsteht dann erst, wenn das volle Gate grün ist:

```bash
gh workflow run release.yml -f tag=v0.2.0 -f tests=true
```

Nur die Tests, ohne Paket: `gh workflow run quality.yml --ref main`. Pull Requests und Merges auf `main` prüfen nur Guardrails, rustfmt und Clippy.

Einen bestehenden Tag baust du nach mit `gh workflow run release.yml -f tag=v0.1.0`. Ein Paket, das schon im Release liegt, wird dabei ersetzt.

## Nightly

[.github/workflows/nightly.yml](../../.github/workflows/nightly.yml) baut jede Nacht um 02:17 UTC den Stand von `main`, sofern es seit dem letzten Nightly neue Commits gibt. Von Hand: `gh workflow run nightly.yml --ref main`.

| Paket | Gebaut in | Danach installiert und gestartet (`xbabel --check`) auf |
| --- | --- | --- |
| Arch | `archlinux:base-devel` | Arch |
| `.deb` | `ubuntu:24.04` | Ubuntu 24.04 und 26.04, Debian 13 |
| `.rpm` | `fedora:43` | Fedora 43 und 44, openSUSE Tumbleweed |
| Flatpak | Freedesktop-SDK 25.08 | Runner (Ubuntu) |

- Die Dateien liegen in der Vorabversion `nightly`. Jeder erfolgreiche Lauf auf `main` ersetzt sie samt Tag; veröffentlicht wird nur, wenn alle Pakete gebaut, installiert und gestartet sind.
- Die Version hat die Form `0.1.0.20261230.0215.gabc1234` (Cargo-Version, Zeit des Commits in UTC, Commit). Sie ist neuer als `0.1.0` und älter als `0.1.1`.
- Ein Pull Request, der `packaging/` oder den Workflow ändert, baut und testet mit, ohne zu veröffentlichen.
- Tests und Clippy laufen hier nicht, das macht der Quality-Workflow.
- Warum das Flatpak den Browser ausserhalb der Sandbox startet: [ADR-0042](../adr/0042-the-flatpak-starts-the-browser-on-the-computer.md).

## Installieren

```bash
gh release download v0.2.0 --repo d0dg3r/xbabel --pattern '*.pkg.tar.zst' --pattern SHA256SUMS
sha256sum -c SHA256SUMS
sudo pacman -U xbabel-0.2.0-1-x86_64.pkg.tar.zst
```

Solange das Repo privat ist, kann nur herunterladen, wer Zugriff auf das Repo hat.

Lokal ohne Release, aus dem aktuellen Checkout:

```bash
cd packaging/arch && makepkg -si
```

## Einrichtung

Keine. Der Workflow lädt mit dem eingebauten `GITHUB_TOKEN` hoch (`permissions: contents: write`).

## Historie für das öffentliche Repository umschreiben

Vor der Veröffentlichung wird die Historie von `main` umgeschrieben ([ADR-0037](../adr/0037-public-release-with-rewritten-history.md)). Das macht [scripts/dev/public-release/rewrite-history.sh](../../scripts/dev/public-release/rewrite-history.sh).

**Abhängigkeit:** `git-filter-repo` muss installiert sein (Arch: `sudo pacman -S git-filter-repo`). Fehlt es, bricht das Skript mit einer Zeile ab.

```bash
scripts/dev/public-release/rewrite-history.sh \
  ~/.config/xbabel-release/replacements.txt . ../xbabel-public.git
```

- Die Ersetzungsliste (Format von `git filter-repo --replace-text`) liegt ausserhalb des Repos. Liegt sie im Quell-Repository, bricht das Skript ab. Ihr Inhalt gehört nie in ein Ticket, einen Commit oder einen Chat.
- Das Skript legt im Zielverzeichnis einen frischen Bare-Klon an, nur mit `main` und ohne Tags. Der Checkout und das Quell-Repository bleiben unverändert.
- Ersetzt werden Dateiinhalte und Commit-Nachrichten. Der Owner (die `user.email` des Quell-Repositorys, sonst `XBABEL_OWNER_EMAIL`) wird zu `d0dg3r <5613114+d0dg3r@users.noreply.github.com>`. Fremde Autoren und Mitautoren behalten ihren Namen, ihre Adresse wird zu `contributor-N@example.com`.
- Am Ende sucht das Skript jede linke Seite der Liste in der neuen Historie. Bleibt eine übrig, meldet es nur die Zeilennummer der Liste und endet mit einem Fehler.
- Gepusht wird nicht. Der Test dazu: `scripts/dev/public-release/test-rewrite-history.sh` (Wegwerf-Repository, erfundene Adressen).

## Public release

Cutover-Checkliste für die Veröffentlichung ([ADR-0037](../adr/0037-public-release-with-rewritten-history.md), [Spec](../specs/public-release/spec.md), ausgeführt in [Ticket 06](../specs/public-release/issues/06-cutover.md)). Die Schritte laufen **in dieser Reihenfolge**; jeder erledigte Schritt bekommt mit Datum einen Eintrag unter `## Comments` von Ticket 06.

Zwei Stopps gehören dem Owner:

- **Stopp 1 (Schritt 5):** Gepusht wird erst nach dem ausdrücklichen OK des Owners in der Session. Ohne dieses OK geht nichts nach GitHub.
- **Stopp 2 (Schritt 11):** Den Schalter auf «public» legt der Owner selbst um. Kein Agent macht das.

**Die Ersetzungsliste** (Default `~/.config/xbabel-release/replacements.txt`) enthält echte Adressen und Namen. Ihr Inhalt wird nie in ein Ticket, einen Kommentar, eine Commit-Message oder einen Chat kopiert, auch nicht auszugsweise. Die Skripte geben nur Zeilennummern und Zahlen aus, und nur das wird weitergegeben.

### 1. Freeze

Nur `main` kommt ins neue Repository. Vorher wird jeder laufende Branch gemergt oder verworfen, jeder mit Notiz in Ticket 06:

- `feat/teams-personal-presence-read`: seit PR #72 in `main`.
- `feat/obsidian-craft-pass-2`, `feat/readme-screenshots`, `feat/public-release` (mit der Integration `feat/public-launch`): gemergt oder verworfen.
- Spec [public-readme](../specs/public-readme/spec.md) ist ein Blocker: der Freeze wartet, bis die neue README auf `main` liegt. `feat/public-readme` wird gemergt oder verworfen.
- Die README-Badge für den Quality-Workflow (Schritt 10) muss vor dem Freeze auf `main` liegen, damit nach dem Umschreiben kein Commit mehr nötig ist. Erledigt am 2026-12-11 auf `feat/public-launch` (erste Zeile der Badge-Reihe in der README); sie kommt mit dem Merge von `feat/public-launch` nach `main`.

```bash
git fetch --all --prune
git switch main && git pull --ff-only origin main
git branch -a --no-merged main   # was noch nicht in main ist
./scripts/check-agent-guardrails.sh && ./scripts/quality-gate.sh
```

Ab hier bis zum Push (Schritt 6) wird nichts mehr gemergt.

### 2. Historie umschreiben und prüfen

```bash
git status --short   # muss leer sein
scripts/dev/public-release/rewrite-history.sh \
  ~/.config/xbabel-release/replacements.txt . ../xbabel-public.git
```

Das Skript endet mit seiner eigenen Prüfung (keine linke Seite der Liste mehr in der neuen Historie). Zusätzlich:

```bash
git -C ../xbabel-public.git branch -a              # nur main
git -C ../xbabel-public.git tag                    # leer
git -C ../xbabel-public.git log --format='%an <%ae>|%cn <%ce>' | sort -u
#   → d0dg3r <5613114+d0dg3r@users.noreply.github.com>, Bots und fremde Namen mit
#     contributor-N@example.com oder users.noreply.github.com; keine andere Adresse
git rev-list --count main; git -C ../xbabel-public.git rev-list --count main   # gleich
git clone ../xbabel-public.git ../xbabel-public-check
(cd ../xbabel-public-check && ./scripts/check-agent-guardrails.sh)   # Baum der neuen Historie
```

### 3. Altes Repository umbenennen und archivieren

```bash
gh repo rename xbabel-private --repo d0dg3r/xbabel --yes
gh repo archive d0dg3r/xbabel-private --yes
```

Nach dem Umbenennen leitet GitHub `d0dg3r/xbabel` auf `xbabel-private` um, bis Schritt 4 den Namen neu belegt. Ab dann zeigt der Name auf das neue Repository.

### 4. Neues privates `d0dg3r/xbabel` anlegen

```bash
gh repo create d0dg3r/xbabel --private \
  --description "$(gh repo view d0dg3r/xbabel-private --json description -q .description)"
```

Leer anlegen: keine README, keine Lizenz, kein `.gitignore` von GitHub.

Soll GitHub Actions aus sein (beim Umzug war das wegen der Abrechnung so), vor dem ersten Push abschalten. Sonst startet der Push auf `main` den Quality-Workflow:

```bash
gh api -X PUT repos/d0dg3r/xbabel/actions/permissions -F enabled=false
```

### 5. Stopp: OK des Owners

Der Agent hält hier an und fragt. Er zeigt dazu nur das Ergebnis von Schritt 2 (Zahlen, Identität, Branch-Liste), nie die Ersetzungsliste. Weiter erst mit dem ausdrücklichen OK des Owners in der Session.

### 6. `main` pushen

```bash
git -C ../xbabel-public.git push https://github.com/d0dg3r/xbabel.git main:main
gh repo edit d0dg3r/xbabel --default-branch main
```

### 7. Forgejo-Spiegel

Den bestehenden Forgejo-Spiegel `<forgejo>/<owner>/xbabel` löschen und als Pull-Mirror von `https://github.com/d0dg3r/xbabel.git` neu anlegen. Der alte Spiegel trägt die alte Historie. Ein Release-Token braucht es nicht: Der Release-Workflow läuft auf GitHub mit dem eingebauten `GITHUB_TOKEN` (siehe [Einrichtung](#einrichtung)).

### 8. Lokale Remotes und `user.email`

Lokale Clones und Worktrees tragen die alte Historie. Das alte `origin` wird zu `private`, das neue Repository zu `origin`, und Commits laufen ab jetzt unter der noreply-Adresse:

```bash
git remote rename origin private
git remote set-url private https://github.com/d0dg3r/xbabel-private.git
git remote add origin https://github.com/d0dg3r/xbabel.git
git fetch origin
git config user.name d0dg3r
git config user.email 5613114+d0dg3r@users.noreply.github.com
```

Gearbeitet wird danach in einem frischen Clone (`git clone https://github.com/d0dg3r/xbabel.git`, dort dieselben zwei `git config`-Zeilen). Der alte Clone bleibt nur zum Nachschlagen.

### 9. `v0.1.0` taggen und auf das Arch-Paket warten

`Cargo.toml` steht schon auf `0.1.0`.

```bash
git tag -a v0.1.0 -m "xbabel 0.1.0"
git push origin v0.1.0
# GitHub → Actions → release
gh release view v0.1.0 --repo d0dg3r/xbabel --json assets -q '.assets[].name'
#   → xbabel-0.1.0-1-x86_64.pkg.tar.zst, SHA256SUMS
```

Ist Actions aus, baut der Tag nichts. Dann das Paket lokal aus dem frischen Clone bauen und hochladen:

```bash
cd packaging/arch && makepkg --syncdeps
sha256sum xbabel-0.1.0-1-x86_64.pkg.tar.zst > SHA256SUMS
gh release create v0.1.0 --repo d0dg3r/xbabel --verify-tag --title "xbabel 0.1.0" \
  xbabel-0.1.0-1-x86_64.pkg.tar.zst SHA256SUMS
```

Danach den Installations-Befehl der README einmal gegen das Release ausführen.

### 10. GitHub-Einstellungen

```bash
gh repo edit d0dg3r/xbabel \
  --add-topic rust --add-topic gpui --add-topic linux --add-topic calendar \
  --add-topic microsoft-teams --add-topic desktop-app --add-topic caldav --add-topic matrix \
  --enable-issues=true --enable-discussions=false
gh api -X PUT repos/d0dg3r/xbabel/private-vulnerability-reporting
# Die nächsten zwei Zeilen nur, wenn Actions an ist; sonst vorher lokal ./scripts/quality-gate.sh
gh workflow run quality.yml --repo d0dg3r/xbabel --ref main
gh run watch --repo d0dg3r/xbabel   # muss grün enden
```

- **Topics:** `rust`, `gpui`, `linux`, `calendar`, `microsoft-teams`, `desktop-app`, `caldav`, `matrix`.
- **Social preview:** GitHub → Settings → General → Social preview → `assets/social-preview.png` hochladen (1280×640; dafür gibt es keine API). Neu bauen mit `scripts/dev/public-release/social-preview.sh` (Lockup + Today-Bild aus `docs/screenshots/`).
- **Issues an, Discussions aus.**
- **Private vulnerability reporting an** (Settings → Security), passend zu `SECURITY.md`.
- **Quality-Workflow grün** mit README-Badge (ohne Actions zeigt die Badge keinen Status):
  `[![quality](https://github.com/d0dg3r/xbabel/actions/workflows/quality.yml/badge.svg)](https://github.com/d0dg3r/xbabel/actions/workflows/quality.yml)`

### 11. Stopp: Der Owner schaltet auf public

Der Owner legt den Schalter selbst um (Settings → General → Danger Zone → *Change visibility*). Das ist der einzige nicht umkehrbare Schritt; kein Agent führt ihn aus, auch nicht per `gh repo edit --visibility`.
