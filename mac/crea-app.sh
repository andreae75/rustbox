#!/bin/bash
# Crea l'app per Mac di un programma di Rustbox e la mette in ~/Applications/Rustbox.
# Uso, dalla cartella del programma:  macos/crea-app.sh  (che chiama questo script)
# Legge macos/app.conf:
#   NOME=Portolano                      il nome dell'app e del file eseguibile
#   PACCHETTO=portolano-macos           il pacchetto cargo da compilare
#   ICONA=data/portolano.svg            l'icona (SVG, disegnata da Quick Look)
#   ID=io.github.andreae75.portolano    l'identificativo del pacchetto
#   CATEGORIA=public.app-category.productivity
#   DOCUMENTI='<dict>…</dict>'          (facoltativo) i tipi di file che apre, per «Apri con»
#   IMPORTATI='<dict>…</dict>'          (facoltativo) i tipi di file da far conoscere a macOS
#   RISORSE="cartella …"                (facoltativo) altre cose da copiare in Resources
set -euo pipefail
PROGETTO="$(pwd)"
source macos/app.conf
DEST="${1:-$HOME/Applications/Rustbox}"
VERSIONE=$(cargo metadata --format-version 1 --no-deps | jq -r --arg p "$PACCHETTO" '.packages[] | select(.name == $p) | .version')
LAVORO=target/macos-app
APP="$LAVORO/$NOME.app"

cargo build --release -p "$PACCHETTO"

rm -rf "$LAVORO" && mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp "target/release/$NOME" "$APP/Contents/MacOS/$NOME"
for r in ${RISORSE:-}; do cp -R "$r" "$APP/Contents/Resources/"; done

# L'icona: l'SVG disegnato a 1024 punti da svg-png (di rustbox), poi tutte le misure che chiede macOS.
RUSTBOX="$(cd "$(dirname "$0")/.." && pwd)"
cargo build --release --quiet --bin svg-png --manifest-path "$RUSTBOX/Cargo.toml" --target-dir "$PROGETTO/target/rustbox"
GRANDE="$LAVORO/icona.png"
"$PROGETTO/target/rustbox/release/svg-png" "$ICONA" "$GRANDE" 1024
SET="$LAVORO/$NOME.iconset"; mkdir -p "$SET"
for n in 16 32 128 256 512; do
  sips -z $n $n "$GRANDE" --out "$SET/icon_${n}x${n}.png" >/dev/null
  sips -z $((n * 2)) $((n * 2)) "$GRANDE" --out "$SET/icon_${n}x${n}@2x.png" >/dev/null
done
iconutil -c icns "$SET" -o "$APP/Contents/Resources/$NOME.icns"

cat > "$APP/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key><string>$NOME</string>
  <key>CFBundleDisplayName</key><string>$NOME</string>
  <key>CFBundleIdentifier</key><string>$ID</string>
  <key>CFBundleExecutable</key><string>$NOME</string>
  <key>CFBundleIconFile</key><string>$NOME</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>$VERSIONE</string>
  <key>CFBundleVersion</key><string>$VERSIONE</string>
  <key>LSMinimumSystemVersion</key><string>11.0</string>
  <key>LSApplicationCategoryType</key><string>${CATEGORIA:-public.app-category.utilities}</string>
  <key>NSHighResolutionCapable</key><true/>
  <key>NSSupportsAutomaticGraphicsSwitching</key><true/>
  <key>NSHumanReadableCopyright</key><string>Rustbox · MIT</string>
  <key>CFBundleDevelopmentRegion</key><string>it</string>
  <key>CFBundleLocalizations</key>
  <array><string>it</string><string>en</string><string>de</string><string>es</string><string>fr</string><string>pt</string></array>
  <key>CFBundleDocumentTypes</key><array>${DOCUMENTI:-}</array>
  <key>UTImportedTypeDeclarations</key><array>${IMPORTATI:-}</array>
</dict>
</plist>
EOF
plutil -lint "$APP/Contents/Info.plist" >/dev/null

# Firma locale (ad hoc): basta per aprirla su questo Mac.
codesign --force --sign - "$APP"

mkdir -p "$DEST"
rm -rf "$DEST/$NOME.app"
cp -R "$APP" "$DEST/"
# Il Finder deve sapere quali file apre.
/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister -f "$DEST/$NOME.app"
echo "Pronta: $DEST/$NOME.app"
