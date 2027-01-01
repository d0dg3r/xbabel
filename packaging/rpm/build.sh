#!/usr/bin/env bash
# Zweck: .rpm für Fedora und openSUSE Tumbleweed bauen, im Container der älteren Fedora-Version.
# Aufruf: docker run --rm -v "$PWD:/src" -v /mnt/build:/build -w /src -e VERSION=0.1.0 -e OUT=/src/out \
#           fedora:43 bash packaging/rpm/build.sh
# Kontext: .github/workflows/nightly.yml. Paketdaten stehen in xbabel.spec.
set -euo pipefail
: "${VERSION:?}" "${OUT:?}"

dnf install -y --setopt=install_weak_deps=False \
  rust cargo gcc-c++ make cmake clang clang-devel pkgconf-pkg-config git rpm-build \
  libxkbcommon-devel libxkbcommon-x11-devel wayland-devel vulkan-loader-devel \
  libX11-devel libxcb-devel libXext-devel libXfixes-devel \
  libXdamage-devel libXrandr-devel libXcomposite-devel \
  libdrm-devel mesa-libgbm-devel libva-devel \
  fontconfig-devel freetype-devel openssl-devel alsa-lib-devel pulseaudio-libs-devel \
  dbus-devel glib2-devel libzstd-devel pipewire-devel

export CARGO_HOME=/build/cargo CARGO_TARGET_DIR=/build/target CARGO_INCREMENTAL=0
export RUSTFLAGS="--remap-path-prefix=$PWD=/build/xbabel"
cargo build --release --locked -p xbabel-app
"$CARGO_TARGET_DIR/release/xbabel-app" --check
# Fehlen die PipeWire-Header, baut die Engine still ohne diese Kameras.
grep -q xbabel-camera "$CARGO_TARGET_DIR/release/xbabel-app" || { echo "PipeWire-Kamera fehlt im Binary" >&2; exit 1; }

rpmbuild -bb packaging/rpm/xbabel.spec \
  --define "_topdir /build/rpm" --define "xbabel_version $VERSION" \
  --define "xbabel_src $PWD" --define "xbabel_bin $CARGO_TARGET_DIR/release/xbabel-app"
mkdir -p "$OUT"
cp /build/rpm/RPMS/x86_64/xbabel-*.rpm "$OUT/"
rpm -qp --requires "$OUT"/xbabel-*.rpm
