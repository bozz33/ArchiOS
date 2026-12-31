#!/bin/sh
# Qualification W1.1-D/E : installe 7-Zip 26.02 x64 via `wce install` dans
# Wine 11.0 (runtime importé localement), crée et extrait une archive,
# vérifie le SHA-256, teste fermeture/relance, remove, réinstallation et purge.
# À exécuter dans le conteneur de laboratoire (Xvfb fourni par l'image de build).
set -eu

WCE=${WCE:-/build/wce}
DATA=${WCE_DATA_DIR:-/tmp/wce-w11-data}
WORK=${WORK:-/tmp/wce-w11-work}
INSTALLER=${INSTALLER:-/artifacts/7zip/7z2602-x64.exe}
RUNTIME_ID=${RUNTIME_ID:-wine-11.0-x86_64}
MANIFEST=${MANIFEST:-/build/wine-11.0-runtime.json}
RUNTIME_TREE=${RUNTIME_TREE:-/build/runtime}

export WCE_DATA_DIR="$DATA"
# Pas d'invite interactive wine-mono/wine-gecko dans ce laboratoire 7-Zip.
export WINEDLLOVERRIDES="${WINEDLLOVERRIDES:-mscoree,mshtml=}"
export WINEDEBUG="${WINEDEBUG:--all}"
rm -rf "$DATA" "$WORK"
mkdir -p "$WORK/extract"

"$WCE" init
"$WCE" runtime import "$MANIFEST" --files-root "$RUNTIME_TREE" --json
"$WCE" runtime verify "$RUNTIME_ID" --json
"$WCE" runtime select wine "$RUNTIME_ID" --allow-experimental
"$WCE" doctor --json

xvfb-run -a "$WCE" install "$INSTALLER" \
  --id 7zip --name "7-Zip 26.02" \
  --executable 'C:\Program Files\7-Zip\7z.exe' \
  --allow-experimental -- /S

printf 'ArchiOS W1.1 qualification 7-Zip\n' > "$WORK/hello.txt"
cp "$WORK/hello.txt" "$WORK/hello.reference"
WIN_WORK="Z:$(printf '%s' "$WORK" | sed 's#/#\\#g')"

xvfb-run -a "$WCE" run 7zip -- a "$WIN_WORK\\archive.7z" "$WIN_WORK\\hello.txt"
rm -f "$WORK/hello.txt"
xvfb-run -a "$WCE" run 7zip -- x "$WIN_WORK\\archive.7z" "-o$WIN_WORK\\extract" -y
cmp "$WORK/hello.reference" "$WORK/extract/hello.txt"
sha256sum "$WORK/hello.reference" "$WORK/extract/hello.txt"

# Fermeture puis nouvelle invocation du processus 7-Zip sur l'archive.
xvfb-run -a "$WCE" run 7zip -- t "$WIN_WORK\\archive.7z"

"$WCE" list --json
"$WCE" remove 7zip --json
test -d "$DATA/prefixes/7zip"

# Réinstallation avec réutilisation du préfixe existant.
xvfb-run -a "$WCE" install "$INSTALLER" \
  --id 7zip --name "7-Zip 26.02" \
  --executable 'C:\Program Files\7-Zip\7z.exe' \
  --allow-experimental --reuse-prefix -- /S
xvfb-run -a "$WCE" run 7zip -- t "$WIN_WORK\\archive.7z"

"$WCE" remove 7zip --purge --json
test ! -e "$DATA/prefixes/7zip"
"$WCE" recover --json
