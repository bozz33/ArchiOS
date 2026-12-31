#!/bin/sh
# Génère le manifeste WCE (schéma 2) d'un arbre Wine installé.
# Usage : provision-runtime.sh <arbre-runtime> <manifeste-sortie> <binaire-wce> [id]
# Les bibliothèques système nécessaires (ELF NEEDED + bibliothèques chargées
# par dlopen dans cette configuration) sont déclarées dans le manifeste mais
# ne sont jamais copiées dans le runtime. Les bibliothèques internes du runtime
# (ntdll.so, win32u.so, etc.) sont exclues des dépendances hôte.
set -eu

TREE=$1
OUT=$2
WCE=$3
ID=${4:-wine-11.0-x86_64}
EXPECTED_SHA256=${EXPECTED_SHA256:-c07a6857933c1fc60dff5448d79f39c92481c1e9db5aa628db9d0358446e0701}
# Bibliothèques optionnelles effectivement détectées par ./configure pour
# cette construction (Wine les charge via dlopen).
DLOPEN_LIBS=${WINE_DLOPEN_LIBS:-"libXcomposite.so.1 libXcursor.so.1 libXfixes.so.3 libXi.so.6 libXinerama.so.1 libXrandr.so.2 libXrender.so.1 libfontconfig.so.1 libfreetype.so.6 libgnutls.so.30 libgssapi_krb5.so.2 libkrb5.so.3"}

tmp=$(mktemp)
(
  cd "$TREE"
  find . -type f | LC_ALL=C sort | while IFS= read -r file; do
    magic=$(od -An -N4 -tx1 "$file" | tr -d ' \n')
    [ "$magic" = "7f454c46" ] || continue
    readelf -d "$file" 2>/dev/null | sed -n 's/.*(NEEDED).*\[\(.*\)\]/\1/p'
  done
) | LC_ALL=C sort -u > "$tmp.raw"

: > "$tmp"
while IFS= read -r lib; do
  [ -n "$lib" ] || continue
  if [ -z "$(find "$TREE" -type f -name "$lib" -print -quit)" ]; then
    echo "$lib" >> "$tmp"
  fi
done < "$tmp.raw"
for lib in $DLOPEN_LIBS; do
  echo "$lib" >> "$tmp"
done
LC_ALL=C sort -u -o "$tmp" "$tmp"
rm -f "$tmp.raw"

set --
while IFS= read -r lib; do
  [ -n "$lib" ] && set -- "$@" --system-lib "$lib"
done < "$tmp"

"$WCE" runtime manifest "$TREE" \
  --id "$ID" \
  --kind wine \
  --version 11.0 \
  --license "LGPL-2.1-or-later" \
  --source "https://dl.winehq.org/wine/source/11.0/wine-11.0.tar.xz" \
  --source-sha256 "$EXPECTED_SHA256" \
  --qualification experimental \
  --entrypoint bin/wine \
  --architecture x86_64 \
  "$@" \
  --output "$OUT"

echo "Bibliothèques système déclarées :"
cat "$tmp"
rm -f "$tmp"
