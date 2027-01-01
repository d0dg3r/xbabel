#!/usr/bin/env bash
# Zweck: .deb für Debian und Ubuntu bauen, im Container ubuntu:24.04 (ältestes Ziel, damit glibc passt).
# Aufruf: docker run --rm -v "$PWD:/src" -v /mnt/build:/build -w /src -e VERSION=0.1.0 -e OUT=/src/out \
#           ubuntu:24.04 bash packaging/deb/build.sh
# Kontext: .github/workflows/nightly.yml. Verlinkte Bibliotheken findet dpkg-shlibdeps; was GPUI und
#          WebRTC erst zur Laufzeit laden (dlopen), steht unten von Hand.
set -euo pipefail
: "${VERSION:?}" "${OUT:?}"
export DEBIAN_FRONTEND=noninteractive

# Kurze Netz- und DNS-Aussetzer des Runners sollen das Nightly nicht kippen.
fetch() { curl --proto '=https' --tlsv1.2 -sSf --retry 8 --retry-all-errors --retry-delay 10 "$@"; }
echo 'Acquire::Retries "8";' >/etc/apt/apt.conf.d/80-retries

# --- Build-Abhängigkeiten (dieselben wie im Qualitätsgate) ---
apt-get update
apt-get install -y --no-install-recommends \
  ca-certificates curl gnupg git g++ make dpkg-dev \
  pkg-config cmake \
  libxkbcommon-dev libxkbcommon-x11-dev libwayland-dev libvulkan-dev \
  libx11-dev libx11-xcb-dev libxcb1-dev libxext-dev libxfixes-dev \
  libxdamage-dev libxrandr-dev libxcomposite-dev \
  libdrm-dev libgbm-dev libva-dev \
  libfontconfig-dev libfreetype-dev libssl-dev libasound2-dev libpulse-dev \
  libdbus-1-dev libglib2.0-dev libzstd-dev libpipewire-0.3-dev

# --- Clang 21 von apt.llvm.org: das vorgebaute libwebrtc verlangt mindestens 21, Ubuntu 24.04 hat 18 ---
llvm_key=/etc/apt/keyrings/llvm.asc
llvm_fingerprint=6084F3CF814B57C1CF12EFD515CF4D18AF4F7421
mkdir -p /etc/apt/keyrings
fetch https://apt.llvm.org/llvm-snapshot.gpg.key -o "$llvm_key"
[[ "$(gpg --show-keys --with-colons "$llvm_key")" == *"fpr:::::::::$llvm_fingerprint:"* ]] || { echo "Schlüssel von apt.llvm.org ist nicht der erwartete" >&2; exit 1; }
echo "deb [signed-by=$llvm_key] https://apt.llvm.org/noble/ llvm-toolchain-noble-21 main" \
  >/etc/apt/sources.list.d/llvm.list
apt-get update
apt-get install -y --no-install-recommends clang-21 libclang-21-dev
export CC=clang-21 CXX=clang++-21 LIBCLANG_PATH=/usr/lib/llvm-21/lib

# --- Rust: die Version der Distribution ist zu alt für Edition 2024 ---
export CARGO_HOME=/build/cargo RUSTUP_HOME=/build/rustup CARGO_TARGET_DIR=/build/target CARGO_INCREMENTAL=0
fetch https://sh.rustup.rs | sh -s -- -y --profile minimal --no-modify-path
export PATH="$CARGO_HOME/bin:$PATH"
export RUSTFLAGS="--remap-path-prefix=/build=/build --remap-path-prefix=$PWD=/build/xbabel"
cargo build --release --locked -p xbabel-app
"$CARGO_TARGET_DIR/release/xbabel-app" --check
# Fehlen die PipeWire-Header, baut die Engine still ohne diese Kameras.
grep -q xbabel-camera "$CARGO_TARGET_DIR/release/xbabel-app" || { echo "PipeWire-Kamera fehlt im Binary" >&2; exit 1; }

# --- Paketbaum ---
pkg=/build/deb/pkg
rm -rf /build/deb && mkdir -p "$pkg/DEBIAN" /build/deb/debian
packaging/install-files.sh "$CARGO_TARGET_DIR/release/xbabel-app" "$pkg"
strip --strip-unneeded "$pkg/usr/bin/xbabel"

# dpkg-shlibdeps liest debian/control; eine leere Quelle genügt ihm.
printf 'Source: xbabel\n\nPackage: xbabel\nArchitecture: amd64\n' >/build/deb/debian/control
linked="$(cd /build/deb && dpkg-shlibdeps -O pkg/usr/bin/xbabel | sed -n 's/^shlibs:Depends=//p')"
[[ -n "$linked" ]] || { echo "dpkg-shlibdeps nennt keine Bibliotheken" >&2; exit 1; }
loaded="libwayland-client0, libvulkan1, libxkbcommon-x11-0, libx11-6, libx11-xcb1, libxcb1, libxext6, libxfixes3, libxdamage1, libxrandr2, libxcomposite1, libdrm2, libgbm1, libva2, libva-drm2, hicolor-icon-theme"

cat >"$pkg/DEBIAN/control" <<CONTROL
Package: xbabel
Version: $VERSION
Architecture: amd64
Maintainer: d0dg3r <5613114+d0dg3r@users.noreply.github.com>
Installed-Size: $(du -sk "$pkg/usr" | cut -f1)
Depends: $linked, $loaded
Recommends: chromium | chromium-browser | google-chrome-stable | brave-browser | microsoft-edge-stable | vivaldi-stable
Section: net
Priority: optional
Homepage: https://github.com/d0dg3r/xbabel
Description: Desktop communication and calendar hub
 Teams, Jitsi, Meet, SIP, Matrix, Slack, Nextcloud Talk and calendars in one
 window. Teams sessions and meetings need a Chromium-based browser.
CONTROL

mkdir -p "$OUT"
dpkg-deb --root-owner-group --build "$pkg" "$OUT/xbabel_${VERSION}_amd64.deb"
dpkg-deb --info "$OUT/xbabel_${VERSION}_amd64.deb"
