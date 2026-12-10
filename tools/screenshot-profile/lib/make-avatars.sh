#!/usr/bin/env bash
# Erzeugt fiktive Avatar-Silhouetten (keine echten Fotos) nach seed-assets/avatars/.
set -euo pipefail
export PATH="/usr/bin:/bin:/usr/local/bin:/usr/sbin:/sbin:${PATH:-}"
OUT="$(cd "$(dirname "$0")/.." && pwd)/seed-assets/avatars"
mkdir -p "$OUT"
while read -r slug bg fg; do
  magick -size 256x256 "gradient:${bg}-#1b1f27" \
    -fill "$fg" -draw "circle 128,104 128,56" \
    -draw "ellipse 128,250 88,78 180,360" \
    "$OUT/$slug.png"
done <<'LIST'
anna #C9785D #F3D9C9
ben #5D86C9 #D6E2F5
clara #8E6BC2 #E7DDF6
eva #4FA987 #D3F0E3
felix #C2A04E #F5EBCC
greta #B85C8A #F4D5E5
LIST
ls "$OUT"
