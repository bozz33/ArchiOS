#!/bin/bash
# Fresh Wine source and out-of-tree build directory only.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
tag=$1
case "$tag" in wine-11.0|wine-12.0-rc3) ;; *) exit 2;; esac
src=$(realpath "$2")
out=$(realpath -m "$3")
test ! -e "$out"
mkdir -p "$out"/{src,build,modules}
cp -a "$src/." "$out/src/"
cd "$out/src"
for file in "$here"/0001* "$here"/../experimental/"$tag"/0002* "$here"/0003* "$here"/../experimental/"$tag"/0004* "$here"/"$tag"/0005*; do
    patch --batch --fuzz=0 -p1 < "$file"
done
sha256sum -c "$here/$tag/source.sha256"
cd "$out/build"
CFLAGS="-O1 -g0" CROSSCFLAGS="-O1 -g0" "$out/src/configure" --enable-win64 --without-wayland --without-vulkan
targets=(dlls/user32/x86_64-windows/user32.dll dlls/ole32/x86_64-windows/ole32.dll dlls/winex11.drv/winex11.so dlls/win32u/win32u.so)
make -sj5 "${targets[@]}"
cp "${targets[@]}" ../modules/
cd ../modules
sha256sum *.dll *.so >sha256
