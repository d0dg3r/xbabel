#!/usr/bin/env bash
# Zweck: Baut das GitHub-Social-Preview (1280×640) aus dem xbabel-Lockup und dem
#   Today-Bild der headless README-Screenshots (docs/screenshots/today.png).
# Aufruf: scripts/dev/public-release/social-preview.sh [ausgabe.png]
#   Default-Ausgabe: assets/social-preview.png
# Kontext: Nur aus Dateien im Repo, nie vom Desktop. Braucht ImageMagick 7 (`magick`),
#   rsvg-convert (librsvg) und oxipng; die Schrift Inter kommt aus assets/fonts/. Das Bild zeigt nur erfundene
#   Personen aus den Screenshot-Fixtures. Hochladen: GitHub → Settings → Social preview
#   (Checkliste in docs/setup/release.md).
set -euo pipefail

export PATH="/usr/bin:/bin:/usr/local/bin:/usr/sbin:/sbin:${PATH:-}"

die() { echo "social-preview: $*" >&2; exit 1; }

for tool in magick rsvg-convert oxipng; do
  command -v "$tool" >/dev/null || die "missing tool: $tool"
done

repo="$(git rev-parse --show-toplevel)"
out="${1:-$repo/assets/social-preview.png}"
lockup="$repo/assets/icons/xbabel-lockup.svg"
today="$repo/docs/screenshots/today.png"
fonts="$repo/assets/fonts"
[[ -f "$lockup" && -f "$today" ]] || die "lockup or today.png missing"

tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

# --- Lockup gross rendern (SVG 470×160, Faktor 1.15) ---
rsvg-convert -w 540 -h 184 "$lockup" -o "$tmp/lockup.png"

# --- Today-Bild: linker Teil (nächstes Meeting, Agenda, Unread), auf 0.55 skaliert, runde Ecken ---
magick "$today" -crop 1400x1000+0+0 +repage -resize 770x550 "$tmp/shot.png"
magick -size 770x550 xc:black -fill white -draw "roundrectangle 0,0 769,549 14,14" "$tmp/mask.png"
magick "$tmp/shot.png" "$tmp/mask.png" -alpha off -compose CopyOpacity -composite "$tmp/shot-r.png"
# Schatten unter dem Bild
magick "$tmp/shot-r.png" \( +clone -background black -shadow 60x18+0+12 \) +swap \
  -background none -layers merge +repage "$tmp/shot-s.png"

# --- Zusammensetzen auf Navy (#0B132B wie das Lockup) ---
magick -size 1280x640 xc:'#0B132B' \
  "$tmp/lockup.png" -geometry +20+170 -composite \
  -font "$fonts/Inter-Medium.ttf" -pointsize 20 -fill '#CBD5E1' \
  -annotate +66+378 'xbabel is a native Linux desktop hub.' \
  -annotate +66+406 'Calendars, meetings, calls, chat, and mail' \
  -annotate +66+434 'sit on one screen, so you can see' \
  -annotate +66+462 'your day at a glance.' \
  -annotate +66+490 'It takes the useful slice of each original client.' \
  -annotate +66+518 'Everything else stays in that client,' \
  -annotate +66+546 'or becomes a feature request.' \
  -font "$fonts/Inter-Regular.ttf" -pointsize 18 -fill '#94A3B8' \
  -annotate +66+582 'Linux today · macOS next' \
  "$tmp/shot-s.png" -geometry +560+30 -composite \
  -alpha off -depth 8 "$out"

oxipng -o 4 --strip safe -q "$out"
echo "social-preview: $(magick identify -format '%wx%h' "$out") $(stat -c %s "$out") bytes → $out"
