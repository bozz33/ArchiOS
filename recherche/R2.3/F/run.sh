#!/bin/bash
set -euo pipefail
v=$1
m=$2
cd /tmp/zipcase
[[ $DISPLAY == :$((90+v)) && $WINEPREFIX == /tmp/wce23/$v/prefix && $m == f*-way-stock* ]]
export RUN=/tmp/wce23/$v/$m
export WCE_LAB_XDS_DIR="$RUN/pc"
bash /tmp/dsession.sh "$v" "$m"
exec >"$RUN/actions" 2>&1
pid=$(pgrep -fx "pcmanfm --no-desktop $RUN/pc")
grep '/usr/lib/.*libfm-gtk3' /proc/$pid/maps >"$RUN/pc.maps"
LD_LIBRARY_PATH=/tmp/dnd-tools/usr/lib/x86_64-linux-gnu XDG_DATA_DIRS=/tmp/dnd-tools/usr/share:/usr/share \
 /tmp/dnd-tools/usr/bin/xtrace -n -D ":$((7000+$$))" -o "$RUN/fox.log" -- \
 env LD_LIBRARY_PATH=/tmp/E/fix:/tmp/dnd-tools/usr/lib/x86_64-linux-gnu /tmp/dnd-tools/usr/bin/xfe -p 1 "$RUN/xfe" >"$RUN/xfe.log" 2>&1 &
sleep 5
if xdotool search --onlyvisible --name "^Error loading icons$" windowactivate;then xdotool key Return;sleep 1;fi
pid=$(pgrep -fx "/tmp/dnd-tools/usr/bin/xfe -p 1 $RUN/xfe")
grep -F "/tmp/E/fix/libFOX-1.6.so.0" /proc/$pid/maps >"$RUN/fox.maps"
sha256sum /tmp/E/fix/libFOX-1.6.so.0 /tmp/dnd-tools/usr/bin/xfe >"$RUN/fox.sha"
python3 outgoing.py virtual-pc-key physical-pc-key escape-pc escape-xfe
python3 mousecases.py physical-xfe-fast physical-xfe-slow virtual-xfe-slow
python3 outgoing.py physical-xfe-key virtual-xfe-key
python3 extra.py uri
if test -f "$RUN/pc/virtual-pc-key.txt"; then mv "$RUN/pc/virtual-pc-key.txt" "$RUN/from/";fi
python3 extra.py controls
python3 replay.py confirm
echo complete
