# Source only from the disposable lab session.
if [[ $m == *-way* ]]; then
    export XDG_RUNTIME_DIR="$RUN/rt" WAYLAND_DISPLAY=wce-$v
    mkdir -m700 "$XDG_RUNTIME_DIR"
    tools=/tmp/d4/tools/usr
    L=$tools/lib/x86_64-linux-gnu
    env WESTON_MODULE_MAP="headless-backend.so=$L/libweston-14/headless-backend.so" LD_LIBRARY_PATH="$L:$L/weston" "$tools/bin/weston" --no-config --idle-time=0 \
        --backend=headless --renderer=pixman --width=1300 --height=820 \
        --shell="$L/weston/kiosk-shell.so" --socket="$WAYLAND_DISPLAY" >"$RUN/weston.log" 2>&1 &
    echo $! >"$RUN/wpid"
    sleep 1
    env LD_LIBRARY_PATH="$L" "$tools/bin/Xwayland" "$DISPLAY" -geometry 1300x820 -shm -ac -nolisten tcp >"$RUN/x.log" 2>&1 &
else
    Xvfb "$DISPLAY" -screen 0 1300x820x24 -nolisten tcp -ac >"$RUN/x.log" 2>&1 &
fi
echo $! >"$RUN/xpid"
sleep 1
cat "/proc/$(cat "$RUN/xpid")/cmdline" | tr '\0' ' '
xdpyinfo | grep dimensions
unset WAYLAND_DISPLAY XDG_RUNTIME_DIR

