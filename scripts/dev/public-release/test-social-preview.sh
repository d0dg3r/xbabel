#!/usr/bin/env bash
# Zweck: Prüft die öffentliche Social-Preview-Karte (docs/specs/public-readme, Ticket 01)
#        am Artefakt, das ein Besucher oder das Vorschau-Skript sieht.
# Aufruf: ./scripts/dev/public-release/test-social-preview.sh
# Kontext: Eine Prüfung pro Verhalten. Kein Hub- oder Provider-Test.
set -euo pipefail

export PATH="/usr/bin:/bin:/usr/local/bin:/usr/sbin:/sbin:${PATH:-}"

HERE="$(cd "$(dirname "$0")" && pwd)"
REPO="$(cd "${HERE}/../../.." && pwd)"
PREVIEW="${HERE}/social-preview.sh"

fail() { echo "[test-social-preview] FAIL: $*" >&2; exit 1; }

# --- 1) Das Vorschau-Skript zeichnet die alte Dreizeilen-Tagline nicht mehr ---
if grep -F -e 'One native desktop hub' -e 'for calendars, meetings,' -e 'and work chat.' "$PREVIEW" >/dev/null; then
  fail "preview script still draws the old «calendars, meetings, and work chat» lines"
fi

# --- 2) Das Vorschau-Skript zeichnet den festgelegten Pitch ---
script_text="$(cat "$PREVIEW")"
for phrase in \
  'native Linux desktop hub' \
  'Calendars, meetings, calls, chat, and mail' \
  'day at a glance' \
  'useful slice of each original client' \
  'stays in that client' \
  'feature request'; do
  grep -F -q "$phrase" <<<"$script_text" || fail "preview script tagline misses pitch phrase: $phrase"
done

# --- 3) Die eingecheckte Karte zeigt die alte Tagline nicht mehr ---
command -v magick >/dev/null || fail "missing tool: magick"
command -v tesseract >/dev/null || fail "missing tool: tesseract"
card="$REPO/assets/social-preview.png"
[[ -f "$card" ]] || fail "assets/social-preview.png missing"
ocr_tmp="$(mktemp -d)"
trap 'rm -rf "$ocr_tmp"' EXIT
magick "$card" -crop 520x280+40+360 +repage "$ocr_tmp/left.png"
card_ocr="$(tesseract "$ocr_tmp/left.png" stdout --psm 6 2>/dev/null || true)"
if grep -F -e 'work chat' -e 'One native desktop hub' <<<"$card_ocr" >/dev/null; then
  fail "committed social preview still shows the old «calendars, meetings, and work chat» lines"
fi

# --- 4) Die eingecheckte Karte trägt den neuen Pitch ---
for phrase in \
  'native Linux desktop hub' \
  'day at a glance' \
  'feature request'; do
  grep -F -q "$phrase" <<<"$card_ocr" || fail "committed social preview misses pitch phrase: $phrase"
done

# --- 5) Die eingecheckte Karte ist 1280×640 ---
dims="$(magick identify -format '%wx%h' "$card")"
[[ "$dims" == "1280x640" ]] || fail "committed social preview is $dims, expected 1280x640"

# --- 6) Die eingecheckte Karte bleibt unter 1 MB ---
bytes="$(stat -c %s "$card")"
[[ "$bytes" -lt 1048576 ]] || fail "committed social preview is $bytes bytes, expected under 1 MB"

# --- 7) Ein Lauf des Vorschau-Befehls schreibt die neue Karte ---
built="$ocr_tmp/built.png"
"$PREVIEW" "$built" >/dev/null || fail "preview command failed"
[[ -f "$built" ]] || fail "preview command did not write a card"
magick "$built" -crop 520x280+40+360 +repage "$ocr_tmp/built-left.png"
built_ocr="$(tesseract "$ocr_tmp/built-left.png" stdout --psm 6 2>/dev/null || true)"
if grep -F -e 'work chat' -e 'One native desktop hub' <<<"$built_ocr" >/dev/null; then
  fail "preview command still writes the old «work chat» card"
fi
grep -F -q 'native Linux desktop hub' <<<"$built_ocr" || fail "preview command did not write the new pitch card"

# --- 8) Die Karte zeigt weiter das Lockup ---
# Nur der Schriftzug: Die Balken links daneben liest die OCR als Buchstaben.
magick "$card" -crop 280x100+240+215 +repage -resize 200% "$ocr_tmp/lockup.png"
lockup_ocr="$(tesseract "$ocr_tmp/lockup.png" stdout --psm 6 2>/dev/null || true)"
grep -F -qi 'babel' <<<"$lockup_ocr" || fail "social preview no longer shows the lockup"

# --- 9) Die Karte zeigt weiter das Today-Bild ---
magick "$card" -crop 280x80+620+40 +repage -resize 200% "$ocr_tmp/today.png"
today_ocr="$(tesseract "$ocr_tmp/today.png" stdout --psm 6 2>/dev/null || true)"
grep -F -q 'Today' <<<"$today_ocr" || fail "social preview no longer shows the Today picture"

# --- 10) Die Karte zeigt keine echte Adresse ---
# Die Karte nimmt das Today-Bild; OCR auf der Quelle liest die Fixture-Postfächer.
today_src="$REPO/docs/screenshots/today.png"
[[ -f "$today_src" ]] || fail "docs/screenshots/today.png missing"
today_src_ocr="$(tesseract "$today_src" stdout --psm 6 2>/dev/null || true)"
found_example=0
while IFS= read -r addr; do
  [[ -z "$addr" ]] && continue
  domain="${addr##*@}"
  case "$domain" in
    example.com|example.org|example.net|*.example.com|*.example.org|*.example.net)
      found_example=1
      ;;
    *) fail "social preview Today picture shows a non-example address: $addr" ;;
  esac
done < <(grep -Eio '[A-Z0-9._%+-]+@[A-Z0-9.-]+\.[A-Z]{2,}' <<<"$today_src_ocr" || true)
[[ "$found_example" -eq 1 ]] || fail "Today picture OCR found no example-domain mailbox; address scan did not run"

# --- 11) Das Vorschau-Skript baut nur aus Lockup und Today im Repo ---
grep -F -q 'assets/icons/xbabel-lockup.svg' "$PREVIEW" || fail "preview script does not read the lockup"
grep -F -q 'docs/screenshots/today.png' "$PREVIEW" || fail "preview script does not read the Today picture"

echo "[test-social-preview] OK"
