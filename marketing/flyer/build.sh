#!/usr/bin/env bash
# Builds the flyer PDFs (print file with bleed + preview without bleed).
# Needs the Typst CLI (>= 0.14) on PATH or in $TYPST, plus curl and unzip
# for the one-time font download into ./fonts (not committed).
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
root="$(cd "$here/../.." && pwd)"
typst="${TYPST:-typst}"
bleed="${BLEED:-3mm}"
fonts="$here/fonts"

if [ ! -f "$fonts/Kalam-Bold.ttf" ]; then
  tmp="$(mktemp -d)"
  trap 'rm -rf "$tmp"' EXIT
  mkdir -p "$fonts"
  curl -sSfL -o "$tmp/inter.zip" https://github.com/rsms/inter/releases/download/v4.1/Inter-4.1.zip
  curl -sSfL -o "$tmp/jbm.zip" https://github.com/JetBrains/JetBrainsMono/releases/download/v2.304/JetBrainsMono-2.304.zip
  unzip -qo "$tmp/inter.zip" -d "$tmp/inter"
  unzip -qo "$tmp/jbm.zip" -d "$tmp/jbm"
  cp "$tmp"/inter/extras/ttf/Inter-{Regular,Medium,SemiBold,Bold,Black}.ttf \
     "$tmp"/inter/extras/ttf/InterDisplay-{Bold,Black}.ttf \
     "$tmp"/jbm/fonts/ttf/JetBrainsMono-{Regular,Medium,Italic,MediumItalic}.ttf "$fonts/"
  for f in Kalam-Regular Kalam-Bold; do
    curl -sSfL -o "$fonts/$f.ttf" "https://github.com/google/fonts/raw/main/ofl/kalam/$f.ttf"
  done
fi

compile() {
  "$typst" compile --root "$root" --font-path "$fonts" --ignore-system-fonts \
    --package-path "$root/backend/vendor/typst-packages" \
    --input "bleed=$1" "$here/flyer.typ" "$2"
}

compile "$bleed" "$here/flyer-dinlang-druck.pdf"
compile 0mm "$here/flyer-dinlang-vorschau.pdf"
echo "Wrote flyer-dinlang-druck.pdf (bleed $bleed) and flyer-dinlang-vorschau.pdf"
