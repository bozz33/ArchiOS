#!/bin/bash
# Reference commands for the isolated 1300x820 displays. Run sections separately.
set -eu
case "$1" in
weston)
export RUN=/tmp/wce23/11/westG;mkdir -p "$RUN";cd "$RUN";export XDG_RUNTIME_DIR=$RUN/rt WAYLAND_DISPLAY=wce-g DISPLAY=:119;mkdir -pm700 "$XDG_RUNTIME_DIR";tools=/tmp/d4/tools/usr;L=$tools/lib/x86_64-linux-gnu;
Xvfb :119 -screen 0 1300x820x24 -nolisten tcp -ac >x.log 2>&1 & echo $! >xpid;sleep .7;printf '[xwayland]\npath=%s/bin/Xwayland\n[shell]\npanel-position=none\nlocking=false\n' "$tools" >"$RUN/weston.ini"
env WESTON_DATA_DIR=$tools/share/weston WESTON_MODULE_MAP="x11-backend.so=$L/libweston-14/x11-backend.so;xwayland.so=$L/libweston-14/xwayland.so;weston-desktop-shell=$tools/libexec/weston-desktop-shell" LD_LIBRARY_PATH="$L:$L/weston" "$tools/bin/weston" --config="$RUN/weston.ini" --idle-time=0 --backend=x11 --renderer=pixman --width=1300 --height=820 --shell="$L/weston/desktop-shell.so" --socket="$WAYLAND_DISPLAY" --xwayland >"$RUN/weston.log" 2>&1 & echo $! >wpid
sleep 2
mkdir pc physical
printf 'ArchiOS R2.2\n' >physical/alpha.txt
env -u DISPLAY GDK_BACKEND=wayland WAYLAND_DEBUG=client dbus-run-session -- pcmanfm --no-desktop "$RUN/pc" >pc.log 2>&1 & echo $! >ppid
sleep 2
env -u WAYLAND_DISPLAY GDK_BACKEND=x11 DISPLAY=:0 /tmp/dnd-tools/usr/bin/xtrace -n -D :4810 -o "$RUN/wire.log" -- dbus-run-session -- pcmanfm --no-desktop "$RUN/physical" >source.log 2>&1 & echo $! >spid
sleep 4
xdotool windowfocus 0x200005;xdotool mousemove 820 163;sleep .4;xdotool keydown Control_L mousedown 1;sleep .2;for x in 800 743 613 520 431 372 302;do xdotool mousemove $x $((440-x/3));sleep .22;done;sleep .4;DISPLAY=:0 xwininfo -root -tree >tree;xdotool mouseup 1 keyup Control_L;sleep 1;ls pc;grep -E 'SetSelectionOwner.*XdndSelection|ClientMessage.*XdndEnter' wire.log|tail -4|cut -c1-150;grep -i xdnd weston.log|tail -3
;;
mutter)
export RUN=/tmp/wce23/11/mutterG;mkdir -p "$RUN";cd "$RUN";export XDG_RUNTIME_DIR=$RUN/rt WAYLAND_DISPLAY=wce-m DISPLAY=:120;mkdir -pm700 "$XDG_RUNTIME_DIR";tools=/tmp/d4/tools/usr;L=$tools/lib/x86_64-linux-gnu;
Xvfb :120 -screen 0 1300x820x24 -nolisten tcp -ac >x.log 2>&1 & echo $! >xpid
sleep 1
( M=/tmp/gm/usr;L=$M/lib/x86_64-linux-gnu;export LD_LIBRARY_PATH=$L:$L/mutter-16 XDG_DATA_DIRS=$M/share:/usr/share GSETTINGS_SCHEMA_DIR=$M/share/glib-2.0/schemas DRI_DRIVER_PATH=/usr/lib/x86_64-linux-gnu/dri __EGL_VENDOR_LIBRARY_DIRS=$M/share/glvnd/egl_vendor.d LIBGL_ALWAYS_SOFTWARE=1 PATH=$M/bin:$PATH;export GSETTINGS_BACKEND=memory MUTTER_DEBUG_DUMMY_MODE_SPECS=1300x820;dbus-run-session -- mutter --nested --wayland --wayland-display=wce-m >mutter.log 2>&1 & echo $! >mpid
)
sleep 4
mkdir pc physical
printf 'ArchiOS R2.2\n' >physical/alpha.txt
env -u DISPLAY GDK_BACKEND=wayland WAYLAND_DEBUG=client dbus-run-session -- pcmanfm --no-desktop "$RUN/pc" >pc.log 2>&1 & echo $! >ppid
sleep 1;export XAUTHORITY=$(echo "$RUN"/rt/.mutter-Xwaylandauth.*);env -u WAYLAND_DISPLAY GDK_BACKEND=x11 DISPLAY=:1 dbus-run-session -- pcmanfm --no-desktop "$RUN/physical" >source.log 2>&1 & echo $! >spid
sleep 4
xdotool windowfocus 0x200004;function shift_window(){ xdotool mousemove "$1" "$2";sleep .25;xdotool mousedown 1;sleep .25;xdotool mousemove "$(($1+20))" "$2";sleep .25;xdotool mousemove "$3" "$2";sleep .4;xdotool mouseup 1;sleep .6;};shift_window 660 184 1000;shift_window 615 135 235
export XAUTHORITY=$(echo "$RUN"/rt/.mutter-Xwaylandauth.*);xdotool mousemove 1008 300;sleep .4;xdotool keydown Control_L mousedown 1;sleep .2;for x in 985 905 812 720 610 500 430 370 310;do xdotool mousemove $x 313;sleep .18;done;sleep .35;DISPLAY=:1 xwininfo -root -tree >tree;DISPLAY=:1 xdotool getmouselocation;xdotool mouseup 1 keyup Control_L;sleep 1;sha256sum physical/* pc/*;grep -E 'wl_data_device.*(enter|drop|offer)' pc.log |tail -5|cut -c1-145
;;
esac
