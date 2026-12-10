# Release und Arch-Paket

Ein Tag `v*` auf GitHub (`d0dg3r/xbabel`) startet [.github/workflows/release.yml](../../.github/workflows/release.yml). Der Workflow baut das Arch-Paket im Container `archlinux:base-devel` mit [packaging/arch/PKGBUILD](../../packaging/arch/PKGBUILD) und lädt es ins GitHub-Release.

```text
git push origin v0.2.0
   → GitHub-Workflow «release»
   → Container archlinux:base-devel: makepkg
   → GitHub-Release v0.2.0: xbabel-0.2.0-1-x86_64.pkg.tar.zst + SHA256SUMS
```

Gebaut wird auf GitHub, weil der Forgejo-Spiegel ein Pull-Mirror ohne Actions ist.

## Release schneiden

1. In `Cargo.toml` unter `[workspace.package]` die `version` anheben, zum Beispiel auf `0.2.0`, und auf `main` mergen. Der Workflow bricht ab, wenn Tag und Cargo-Version nicht übereinstimmen.
2. Tag setzen und pushen:

   ```bash
   git tag -a v0.2.0 -m "xbabel 0.2.0"
   git push origin v0.2.0
   ```

3. Den Lauf unter GitHub → Actions → **release** verfolgen.

Einen bestehenden Tag baust du nach mit `gh workflow run release.yml -f tag=v0.1.0`. Ein Paket, das schon im Release liegt, wird dabei ersetzt.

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
