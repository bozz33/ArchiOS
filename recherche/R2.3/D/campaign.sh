#!/bin/bash
# Enter only on a live, disposable lab display after dsession.sh.
set -euo pipefail
cd /tmp/zipcase
[[ $RUN == /tmp/wce23/1[12]/* && $DISPLAY =~ ^:10[12]$ ]]
case ${RUN##*/} in
  d1-stock) python3 outgoing.py virtual-pc-key ;;
  d1) LD_LIBRARY_PATH=/tmp/dnd-tools/usr/lib/x86_64-linux-gnu XDG_DATA_DIRS=/tmp/dnd-tools/usr/share:/usr/share /tmp/dnd-tools/usr/bin/xfe -p 1 "$RUN/xfe" >"$RUN/xfe.log" 2>&1 & sleep 3;if xdotool search --onlyvisible --name "^Error loading icons$" windowactivate;then xdotool key Return;sleep 1;fi;
    python3 outgoing.py virtual-pc-key physical-pc-key escape-pc escape-xfe physical-xfe-key virtual-xfe-key
    python3 extra.py uri
    mv "$RUN/pc/virtual-pc-key.txt" "$RUN/from/"
    python3 extra.py controls
    python3 replay.py confirm ;;
  d1-way) LD_LIBRARY_PATH=/tmp/dnd-tools/usr/lib/x86_64-linux-gnu XDG_DATA_DIRS=/tmp/dnd-tools/usr/share:/usr/share /tmp/dnd-tools/usr/bin/xtrace -n -D ":$((7000+$$))" -o "$RUN/fox.log" -- /tmp/dnd-tools/usr/bin/xfe -p 1 "$RUN/xfe" >"$RUN/xfe.log" 2>&1 & sleep 6;if xdotool search --onlyvisible --name "^Error loading icons$" windowactivate;then xdotool key Return;sleep 1;fi;
    python3 outgoing.py virtual-pc-key physical-pc-key escape-pc physical-xfe-key virtual-xfe-key
    python3 mousecases.py physical-xfe-fast physical-xfe-retry-slow virtual-xfe-slow ;;
  d1-wayclock) bash /tmp/clock-test.sh ;;
  slow|fast2) python3 sweep.py ;;
  *) exit 2 ;;
esac
echo campaign-ok
