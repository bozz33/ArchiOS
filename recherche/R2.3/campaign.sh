#!/bin/bash
set -euo pipefail
v=$1
m=$2
bash /tmp/session.sh "$v" "$m"
export HOME=/tmp/archios LANG=C.UTF-8 WINEDEBUG=-all WINEDLLOVERRIDES=mscoree,mshtml=
root=/tmp/wce23/$v
export DISPLAY=:$((90+v)) WINEPREFIX=$root/prefix PATH=$root/wine/bin:/usr/bin:/bin RUN=$root/$m
cd /tmp/zipcase
exec >"$RUN/actions" 2>&1
LD_LIBRARY_PATH=/tmp/dnd-tools/usr/lib/x86_64-linux-gnu XDG_DATA_DIRS=/tmp/dnd-tools/usr/share:/usr/share /tmp/dnd-tools/usr/bin/xfe -p 1 "$RUN/xfe" >"$RUN/xfe.log" 2>&1 & sleep 3;if xdotool search --onlyvisible --name "^Error loading icons$" windowactivate;then xdotool key Return;sleep 1;fi;
python3 replay.py layout pc xfe ole folder cancel
if [[ $m == inbound* || $m == both ]];then python3 replay.py confirm;fi
bash /tmp/collect.sh
echo complete
