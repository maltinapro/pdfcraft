#!/usr/bin/env bash
# Builds the flyer PDFs (print file with bleed + preview without bleed) and
# the cover letter (generic address; with RECIPIENTS=<csv> also one letter
# per row in anschreiben-a4-serie.pdf).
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

typst_compile() {
  "$typst" compile --root "$root" --font-path "$fonts" --ignore-system-fonts \
    --package-path "$root/backend/vendor/typst-packages" "$@"
}

typst_compile --input "bleed=$bleed" "$here/flyer.typ" "$here/flyer-a4-druck.pdf"
typst_compile --input bleed=0mm "$here/flyer.typ" "$here/flyer-a4-vorschau.pdf"
echo "Wrote flyer-a4-druck.pdf (bleed $bleed) and flyer-a4-vorschau.pdf"

letter_inputs=()
[ -n "${SIGNER:-}" ] && letter_inputs+=(--input "signer=$SIGNER")
[ -n "${LETTER_DATE:-}" ] && letter_inputs+=(--input "date=$LETTER_DATE")
typst_compile "${letter_inputs[@]}" "$here/anschreiben.typ" "$here/anschreiben-a4.pdf"
echo "Wrote anschreiben-a4.pdf"

if [ -n "${RECIPIENTS:-}" ]; then
  # Typst only reads files below --root, so the CSV must live inside the repository.
  csv="$(realpath "$RECIPIENTS")"
  case "$csv" in
    "$root"/*) ;;
    *) echo "RECIPIENTS must be a file inside $root" >&2; exit 1 ;;
  esac
  typst_compile "${letter_inputs[@]}" --input "recipients=${csv#"$root"}" \
    "$here/anschreiben.typ" "$here/anschreiben-a4-serie.pdf"
  echo "Wrote anschreiben-a4-serie.pdf (one letter per row of $RECIPIENTS)"
fi
