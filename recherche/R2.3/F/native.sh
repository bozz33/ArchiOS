#!/bin/bash
# Recorded startup and gestures. Run in a fresh disposable lab only.
set -euo pipefail
[[ $HOME == /tmp/archios && ! -e /tmp/wce23/11/nativeF ]]
export RUN=/tmp/wce23/11/nativeF;mkdir -p "$RUN";cd "$RUN";export XDG_RUNTIME_DIR=$RUN/rt WAYLAND_DISPLAY=wce-f DISPLAY=:119;mkdir -pm700 "$XDG_RUNTIME_DIR";tools=/tmp/d4/tools/usr;L=$tools/lib/x86_64-linux-gnu;
Xvfb :119 -screen 0 1300x820x24 -nolisten tcp -ac >x.log 2>&1 & echo $! >xpid;sleep .7;printf '[xwayland]\npath=%s/bin/Xwayland\n[shell]\npanel-position=none\nlocking=false\n' "$tools" >"$RUN/weston.ini"
env WESTON_DATA_DIR=$tools/share/weston WESTON_MODULE_MAP="x11-backend.so=$L/libweston-14/x11-backend.so;xwayland.so=$L/libweston-14/xwayland.so;weston-desktop-shell=$tools/libexec/weston-desktop-shell" LD_LIBRARY_PATH="$L:$L/weston" "$tools/bin/weston" --config="$RUN/weston.ini" --idle-time=0 --backend=x11 --renderer=pixman --width=1300 --height=820 --shell="$L/weston/desktop-shell.so" --socket="$WAYLAND_DISPLAY" --xwayland >"$RUN/weston.log" 2>&1 & echo $! >wpid
sleep 2
mkdir pc physical
printf 'ArchiOS R2.2\n' >physical/alpha.txt
env -u DISPLAY GDK_BACKEND=wayland WAYLAND_DEBUG=client dbus-run-session -- pcmanfm --no-desktop "$RUN/pc" >pc.log 2>&1 & echo $! >ppid
sleep 3
grep -q 'listening on display :0' weston.log
(
cp -a ../rootE/wine .;cp -a ../rootE/prefix2 prefix;cp /tmp/modules/11/f1/*.dll wine/lib/wine/x86_64-windows/;cp /tmp/modules/11/f1/*.dll prefix/drive_c/windows/system32/;cp /tmp/modules/11/f1/*.so wine/lib/wine/x86_64-unix/;
export WINEPREFIX=$RUN/prefix PATH=$RUN/wine/bin:/usr/bin:/bin DISPLAY=:0 WINEDEBUG=+xdnd,+ole,+clipboard
unset WAYLAND_DISPLAY XDG_RUNTIME_DIR
cd /tmp/zipcase;wineserver -p300;wine ./7zFM.exe "Z:\\tmp\\wce23\\11\\nativeF\\physical" >"$RUN/phys.log" 2>&1 & echo $! >"$RUN/phys.pid"
)
sleep 10
xdotool windowfocus 0x200005
xdotool mousemove 360 43;sleep .4;xdotool mousedown 1;sleep .2;xdotool mousemove 500 43;sleep .3;xdotool mousemove 781 43;sleep .4;xdotool mouseup 1;sleep .5
DISPLAY=:0 xwininfo -root -tree >windows
grep -q 'physical.*+459+59' windows
grep -q '0x200002 .*8192x8192' windows
xdotool mousemove 607 221;sleep .5;xdotool mousemove 477 182;sleep .6;DISPLAY=:0 xdotool getmouselocation;xdotool mousedown 1;sleep .3;for x in 492 513 486 443 405 358 320 285;do xdotool mousemove "$x" "$((420-x/2))";sleep .18;done;sleep .5;xdotool mouseup 1;sleep 1;ls pc;grep -E 'DoDragDrop|WCE |XdndFinished from' phys.log |tail -10;grep -E 'wl_data_device.*(enter|drop|offer)' pc.log |tail -4|cut -c1-140
xdotool mousemove 580 260;sleep .4;xdotool click 1;sleep .6
xdotool mousemove 607 221;sleep .5;xdotool mousemove 477 182;sleep .6;DISPLAY=:0 xdotool getmouselocation;xdotool mousedown 1;sleep .3;for x in 492 513 486 443 405 358 320 285;do xdotool mousemove "$x" "$((420-x/2))";sleep .18;done;sleep .5;DISPLAY=:0 xwininfo -id 0x200002 >proxy;DISPLAY=:0 xdotool getmouselocation >>proxy;xdotool mouseup 1;sleep 1;ls pc;grep -E 'DoDragDrop|WCE |XdndFinished from' phys.log |tail -10;grep -E 'wl_data_device.*(enter|drop|offer)' pc.log |tail -4|cut -c1-140
ps -eo args|grep '^/tmp/d4/tools/usr/bin/Xwayland :0' >xwayland.txt
awk '/ole32.dll$|win32u.so$|winex11.so$|user32.dll$/ {print $6}' /proc/$(cat phys.pid)/maps|sort -u|xargs sha256sum >loaded.sha
sha256sum physical/alpha.txt >input.sha
ls -1 pc >received
WINEPREFIX="$RUN/prefix" "$RUN/wine/bin/wineserver" -k
kill "$(cat wpid)"
sleep .5
kill "$(cat xpid)"
