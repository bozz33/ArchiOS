#!/bin/bash
set -euo pipefail
v=$1
cd /tmp/zipcase
[[ $DISPLAY == :$((90+v)) && $WINEPREFIX == /tmp/wce23/$v/prefix ]]
for variant in base fix;do
    m=d1-wayE-$variant
    export RUN=/tmp/wce23/$v/$m
    bash /tmp/dsession.sh "$v" "$m"
    LD_LIBRARY_PATH=/tmp/dnd-tools/usr/lib/x86_64-linux-gnu XDG_DATA_DIRS=/tmp/dnd-tools/usr/share:/usr/share \
      /tmp/dnd-tools/usr/bin/xtrace -n -D ":$((7000+$$))" -o "$RUN/fox.log" -- \
      env LD_LIBRARY_PATH="/tmp/E/$variant:/tmp/dnd-tools/usr/lib/x86_64-linux-gnu" \
      /tmp/dnd-tools/usr/bin/xfe -p 1 "$RUN/xfe" >"$RUN/xfe.log" 2>&1 &
    sleep 5
    if xdotool search --onlyvisible --name "^Error loading icons$" windowactivate;then xdotool key Return;sleep 1;fi
    pid=$(pgrep -fx "/tmp/dnd-tools/usr/bin/xfe -p 1 $RUN/xfe")
    grep -F "/tmp/E/$variant/libFOX-1.6.so.0" /proc/$pid/maps >"$RUN/fox.maps"
    sha256sum "/tmp/E/$variant/libFOX-1.6.so.0" /tmp/dnd-tools/usr/bin/xfe >"$RUN/fox.sha"
    python3 mousecases.py physical-xfe-fast physical-xfe-slow virtual-xfe-slow >"$RUN/actions" 2>&1
    python3 outgoing.py physical-xfe-key escape-xfe >>"$RUN/actions" 2>&1
    bash /tmp/c1collect.sh stop
    kill "$(cat "$RUN/wpid")"
    echo "$m complete"
done
