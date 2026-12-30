#!/bin/bash
# Private display only, from /tmp/zipcase with the session environment.
set -euo pipefail
LD_LIBRARY_PATH=/tmp/dnd-tools/usr/lib/x86_64-linux-gnu XDG_DATA_DIRS=/tmp/dnd-tools/usr/share:/usr/share /tmp/dnd-tools/usr/bin/xfe -p 1 "$RUN/xfe" >"$RUN/xfe.log" 2>&1 & sleep 3;if xdotool search --onlyvisible --name "^Error loading icons$" windowactivate;then xdotool key Return;sleep 1;fi;
python3 outgoing.py escape-pc escape-xfe physical-pc-key physical-xfe-key virtual-xfe-key physical-xfe-key2 virtual-xfe-key2 virtual-pc-key
python3 extra.py uri controls
bash /tmp/c1collect.sh
echo complete
