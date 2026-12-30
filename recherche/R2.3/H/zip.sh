set -eu
v=$1; variant=$2; mode=$3
unset WCE_EARLY_SELECTION WCE_INPUT_RELAY
case $mode in both) export WCE_EARLY_SELECTION=1 WCE_INPUT_RELAY=1;; early) export WCE_EARLY_SELECTION=1;; relay) export WCE_INPUT_RELAY=1;; base) :;; *) exit 2;;esac
export RUN=/tmp/wce23/11/mutterH
cd /tmp/zipcase
export DISPLAY=:0 XAUTHORITY=$(echo "$RUN"/rt/.mutter-Xwaylandauth.*) WINEPREFIX=/tmp/wce23/$v/prefix PATH=/tmp/wce23/$v/wine/bin:/usr/bin:/bin
unset WAYLAND_DISPLAY XDG_RUNTIME_DIR
lib=/tmp/wce23/$v/wine/lib/wine
f=/tmp/modules/$v/$variant
(cd "$f";sha256sum -c sha256;cp *.so "$lib/x86_64-unix/";cp *.dll "$lib/x86_64-windows/";cp *.dll "$WINEPREFIX/drive_c/windows/system32/")
out=$RUN/$v-$variant-zip
mkdir "$out"
export WINEDEBUG=+xdnd,+ole,+clipboard
wineserver -p600
wine ./7zFM.exe "Z:\\tmp\\wce23\\11\\mutterH\\archive\\test.zip" >"$out/phys.log" 2>&1 &
pid=$!
echo "$pid" >"$out/pid"
sleep 6
awk '/ole32.dll$|win32u.so$|winex11.so$|user32.dll$/ {print $6}' /proc/$pid/maps|sort -u|xargs sha256sum >"$out/maps.sha"
