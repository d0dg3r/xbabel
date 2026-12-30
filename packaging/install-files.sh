#!/usr/bin/env bash
# Zweck: Programm, Desktop-Eintrag, Icons und Font-Lizenzen in einen Paketbaum legen.
# Aufruf: packaging/install-files.sh <binary> <zielbaum>   (z. B. target/release/xbabel-app /tmp/pkg)
# Kontext: Gemeinsam für .deb und .rpm. Das PKGBUILD legt dieselben Dateien selbst ab, das Flatpak
#          benennt sie nach seiner App-ID um.
set -euo pipefail

binary="${1:?binary fehlt}"
dest="${2:?Zielbaum fehlt}"
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

install -Dm755 "$binary" "$dest/usr/bin/xbabel"
install -Dm644 "$root/packaging/arch/xbabel.desktop" "$dest/usr/share/applications/xbabel.desktop"

for size in 16 32 64 128 256 512; do
  install -Dm644 "$root/assets/icons/xbabel-$size.png" \
    "$dest/usr/share/icons/hicolor/${size}x${size}/apps/xbabel.png"
done
install -Dm644 "$root/assets/icons/xbabel.svg" \
  "$dest/usr/share/icons/hicolor/scalable/apps/xbabel.svg"
install -Dm644 "$root/assets/icons/xbabel-symbolic.svg" \
  "$dest/usr/share/icons/hicolor/symbolic/apps/xbabel-symbolic.svg"

install -Dm644 "$root/assets/fonts/LICENSE.txt" "$dest/usr/share/doc/xbabel/Inter-LICENSE.txt"
install -Dm644 "$root/assets/fonts/JETBRAINS_MONO_LICENSE.txt" \
  "$dest/usr/share/doc/xbabel/JetBrainsMono-LICENSE.txt"
