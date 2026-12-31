#!/bin/sh
# Construit Wine 11.0 x86-64 (sans Wayland/Vulkan/audio ni tests) à partir de
# l'archive source officielle vérifiée par SHA-256, puis installe l'arbre dans
# un répertoire de staging. Script prévu pour l'image Docker de ce dossier.
set -eu

SOURCE=${1:-/artifacts/wine-11.0/wine-11.0.tar.xz}
EXPECTED_SHA256=${EXPECTED_SHA256:-c07a6857933c1fc60dff5448d79f39c92481c1e9db5aa628db9d0358446e0701}
BUILD_ROOT=${BUILD_ROOT:-/build}
PREFIX=${PREFIX:-/opt/wce/wine-11.0}
JOBS=${JOBS:-4}

actual=$(sha256sum "$SOURCE" | awk '{print $1}')
if [ "$actual" != "$EXPECTED_SHA256" ]; then
  echo "SHA-256 de la source divergente : $actual" >&2
  exit 1
fi

cd "$BUILD_ROOT"
rm -rf wine-11.0 wine-11.0-build stage
tar -xJf "$SOURCE"
mkdir wine-11.0-build
cd wine-11.0-build

../wine-11.0/configure \
  --prefix="$PREFIX" \
  --enable-archs=x86_64 \
  --disable-tests \
  --without-alsa --without-cups --without-dbus --without-gphoto \
  --without-gstreamer --without-oss --without-pcap --without-pulse \
  --without-sane --without-sdl --without-usb --without-v4l2 \
  --without-vulkan --without-wayland \
  > "$BUILD_ROOT/configure.log" 2>&1

make -j"$JOBS" > "$BUILD_ROOT/make.log" 2>&1
make install DESTDIR="$BUILD_ROOT/stage" > "$BUILD_ROOT/install.log" 2>&1

# Arbre runtime seul : pas d'en-têtes ni d'outils de développement.
INSTALLED="$BUILD_ROOT/stage$PREFIX"
RUNTIME="$BUILD_ROOT/runtime"
rm -rf "$RUNTIME"
mkdir -p "$RUNTIME/bin" "$RUNTIME/lib" "$RUNTIME/share"
cp -a "$INSTALLED/lib/wine" "$RUNTIME/lib/"
cp -a "$INSTALLED/share/wine" "$RUNTIME/share/"
cp -a "$INSTALLED/bin/wine" "$INSTALLED/bin/wineserver" "$RUNTIME/bin/"
for link in "$INSTALLED"/bin/*; do
  if [ -L "$link" ] && [ "$(readlink "$link")" = "wine" ]; then
    cp -a "$link" "$RUNTIME/bin/"
  fi
done

echo "runtime tree: $RUNTIME"
