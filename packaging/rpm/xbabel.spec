# Zweck: Paketdaten für das .rpm. Aufruf über packaging/rpm/build.sh, das vorher baut.
# Verlinkte Bibliotheken findet rpmbuild. Was GPUI und WebRTC erst zur Laufzeit laden (dlopen), steht
# unten als Bibliotheksname: den kennen Fedora und openSUSE, die Paketnamen unterscheiden sich.
%global debug_package %{nil}
%global _build_id_links none

Name:           xbabel
Version:        %{xbabel_version}
Release:        1
Summary:        Desktop communication and calendar hub
License:        MIT
URL:            https://github.com/d0dg3r/xbabel
ExclusiveArch:  x86_64
Requires:       hicolor-icon-theme
Requires:       libwayland-client.so.0()(64bit)
Requires:       libvulkan.so.1()(64bit)
Requires:       libxkbcommon-x11.so.0()(64bit)
Requires:       libX11.so.6()(64bit)
Requires:       libX11-xcb.so.1()(64bit)
Requires:       libXext.so.6()(64bit)
Requires:       libXfixes.so.3()(64bit)
Requires:       libXdamage.so.1()(64bit)
Requires:       libXrandr.so.2()(64bit)
Requires:       libXcomposite.so.1()(64bit)
Requires:       libdrm.so.2()(64bit)
Requires:       libgbm.so.1()(64bit)
Requires:       libva.so.2()(64bit)
Requires:       libva-drm.so.2()(64bit)
Recommends:     chromium

%description
Teams, Jitsi, Meet, SIP, Matrix, Slack, Nextcloud Talk and calendars in one
window. Teams sessions and meetings need a Chromium-based browser.

%install
%{xbabel_src}/packaging/install-files.sh %{xbabel_bin} %{buildroot}

%files
/usr/bin/xbabel
/usr/share/applications/xbabel.desktop
/usr/share/icons/hicolor/*/apps/xbabel*
/usr/share/doc/xbabel
