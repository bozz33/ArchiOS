#!/bin/bash
# Run in the isolated Debian builder, never against the checkout.
set -euo pipefail
v=$1
case $v in 11) tag=wine-11.0;; 12) tag=wine-12.0-rc3;; *) exit 2;; esac
src=/s$v
out=/out/$v
mkdir -p /b$v "$out"
cd /b$v
if ! test -f Makefile; then
    CFLAGS="-O1 -g0" CROSSCFLAGS="-O1 -g0" "$src/configure" --enable-win64 --without-wayland --without-vulkan >config.out 2>&1
fi
for mode in base inbound safety both; do
    test ! -e "$out/$mode/done" || continue
    echo "$tag $mode $(date -u)"
    mkdir -p "$out/$mode"
    case $mode in
        inbound) change=(/patch/"$tag"/0002*);;
        safety) change=(/patch/"$tag"/0004*);;
        both) change=(/patch/"$tag"/0002* /patch/"$tag"/0004*);;
        base) change=();;
    esac
    if (( ${#change[@]} )); then
        for f in "${change[@]}"; do patch --batch --fuzz=0 -d "$src" -p1 <"$f"; done
    fi
    make -j5 -s dlls/winex11.drv/winex11.so dlls/win32u/win32u.so dlls/ole32/x86_64-windows/ole32.dll >"$mode.log" 2>&1 || { tail -20 "$mode.log";exit 1; }
    cp dlls/winex11.drv/winex11.so dlls/win32u/win32u.so dlls/ole32/x86_64-windows/ole32.dll "$out/$mode/"
    (cd "$out/$mode"; sha256sum *.so *.dll >sha256;touch done)
    if (( ${#change[@]} )); then
        for ((i=${#change[@]}-1;i>=0;i--)); do patch --batch -R --fuzz=0 -d "$src" -p1 <"${change[i]}"; done
    fi
done
