#!/bin/bash
set -euo pipefail
cd /tmp/zipcase
[[ $RUN == /tmp/wce23/1[12]/d1-wayclock && $DISPLAY =~ ^:10[12]$ ]]
LD_LIBRARY_PATH=/tmp/dnd-tools/usr/lib/x86_64-linux-gnu XDG_DATA_DIRS=/tmp/dnd-tools/usr/share:/usr/share /tmp/dnd-tools/usr/bin/xtrace -n -D ":$((7000+$$))" -o "$RUN/fox.log" -- env LD_PRELOAD=/tmp/fox-clock.so /tmp/dnd-tools/usr/bin/xfe -p 1 "$RUN/xfe" >"$RUN/xfe.log" 2>&1 & sleep 6;if xdotool search --onlyvisible --name "^Error loading icons$" windowactivate;then xdotool key Return;sleep 1;fi;
python3 mousecases.py physical-xfe-fast physical-xfe-retry-slow virtual-xfe-slow
echo clock-ok
