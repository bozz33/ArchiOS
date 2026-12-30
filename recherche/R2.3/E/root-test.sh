#!/bin/bash
# Only the isolated Weston bench, PCManFM already visible at right.
set -euo pipefail
cd /tmp/zipcase
export DISPLAY=:1 WINEDEBUG=+xdnd,+ole,+clipboard
unset WAYLAND_DISPLAY XDG_RUNTIME_DIR
[[ $RUN == /tmp/wce23/11/rootE ]]
for v in 11 12; do
    export WINEPREFIX=/tmp/wce23/$v/prefix PATH=/tmp/wce23/$v/wine/bin:/usr/bin:/bin
    stock=/tmp/modules/$v/d1/ole32.dll
    deploy(){
        cp "$1" /tmp/wce23/$v/wine/lib/wine/x86_64-windows/ole32.dll
        cp "$1" "$WINEPREFIX/drive_c/windows/system32/ole32.dll"
    }
    finish(){ wineserver -k || true; wineserver -w; deploy "$stock"; }
    trap finish EXIT
    for mode in base fix;do
        d=$RUN/$v-$mode
        mkdir "$d"
        test ! -e "$RUN/pc/alpha.txt"
        if [[ $mode == fix ]];then deploy /tmp/E/$v.dll;else deploy "$stock";fi
        wineserver -p180
        wine ./7zFM.exe "Z:\\tmp\\wce23\\11\\rootE\\physical" >"$d/source.log" 2>&1 &
        pid=$!
        sleep 5
        awk '/ole32.dll$|win32u.so$|winex11.so$|user32.dll$/ {print $6}' /proc/$pid/maps|sort -u|xargs sha256sum >"$d/maps.sha"
        xwininfo -root -tree >"$d/windows"
        grep 'physical' "$d/windows"
        export DISPLAY=:119
        xdotool mousemove 303 210;sleep .3;xdotool mousemove 55 182;sleep .6
        DISPLAY=:1 xdotool getmouselocation
        xdotool mousedown 1;sleep .3
        for x in 65 75 125 256 485 650 780 855 904;do xdotool mousemove "$x" "$((175+x/8))";sleep .15;done
        sleep .4;xdotool mouseup 1;sleep 2
        export DISPLAY=:1
        if [[ -e "$RUN/pc/alpha.txt" ]];then mv "$RUN/pc/alpha.txt" "$d/";fi
        grep -E 'DoDragDrop|WCE |XdndFinished from' "$d/source.log" |tail -10 || :
        wineserver -k;wineserver -w
    done
    finish
    trap - EXIT
done
echo complete
