#!/usr/bin/env bash
# Startet xbabel (Build dieses Checkouts) im Screenshot-Jail.
#   ./run.sh [de|en] [extra app args...]
# Ohne Netz, ohne echtes Profil, ohne echten Keyring (siehe lib/jail.sh, README.md).
set -euo pipefail
export PATH="/usr/bin:/bin:/usr/local/bin:/usr/sbin:/sbin:${PATH:-}"
HERE="$(cd "$(dirname "$0")" && pwd)"
LANG_CHOICE="${1:-de}"
[[ $# -gt 0 ]] && shift
case "${LANG_CHOICE}" in
  de) LOCALE=C.UTF-8; IFACE=German ;;
  en) LOCALE=en_US.UTF-8; IFACE=English ;;
  *) echo "usage: run.sh [de|en] [extra args]" >&2; exit 2 ;;
esac
# Leeres Profil: in derselben Sprache seeden (en → englische Inhalte, de → deutsche).
[[ -f "${HERE}/profile/config/xbabel/config.toml" ]] || "${HERE}/reseed.sh" "${LANG_CHOICE}"
# InterfaceLanguage fest in die Profil-Konfiguration schreiben (überschreibt die Locale-Erkennung).
CFG="${HERE}/profile/config/xbabel/config.toml"
sed -i '/^interface_language = /d' "${CFG}"
sed -i "1i interface_language = \"${IFACE}\"" "${CFG}"
# Optional: XBABEL_LAUNCH=personen|calendar|chats|… schreibt den Startbereich in die Config (ein frischer Start öffnet trotzdem Today).
if [[ -n "${XBABEL_LAUNCH:-}" ]]; then
  sed -i "s/^launch_section = .*/launch_section = \"${XBABEL_LAUNCH}\"/" "${CFG}"
fi
# Optional: XBABEL_SCREEN=<name> öffnet die Hub in einem benannten Bildschirmzustand
# (calendar-day, new-chat, settings-sync, … siehe README.md). Nichts davon wird gespeichert;
# der nächste Start ohne die Variable ist ein normaler Start. Die Jail erbt die Variable.
if [[ -n "${XBABEL_SCREEN:-}" ]]; then
  export XBABEL_SCREEN
fi
export TZ=Europe/Zurich LANG="${LOCALE}" LC_ALL="${LOCALE}" LC_MESSAGES="${LOCALE}"
# XBABEL_APP=<pfad> nimmt ein schon gebautes Programm; sonst baut lib/build.sh die Hub.
APP="${XBABEL_APP:-$("${HERE}/lib/build.sh" xbabel-app)}"
# XBABEL_CAPTURE=<ziel.png>: statt eines Fensters auf dem Desktop ein Bild aus einem headless
# sway in der Jail (lib/headless-capture.sh); die Jail bekommt keinen Host-Wayland-Socket.
if [[ -n "${XBABEL_CAPTURE:-}" ]]; then
  exec env JAIL_HEADLESS=1 "${HERE}/lib/jail.sh" "${HERE}/lib/headless-capture.sh" \
    "${XBABEL_CAPTURE}" "${APP}" "$@"
fi
exec "${HERE}/lib/jail.sh" "${APP}" "$@"
