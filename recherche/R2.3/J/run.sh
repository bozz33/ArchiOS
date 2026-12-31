#!/bin/bash
set -euo pipefail
v=$1
export WINEPREFIX=/tmp/wce23/$v/prefix PATH=/tmp/wce23/$v/wine/bin:/usr/bin:/bin
export WCE_LAB_STAGE=1 XAUTHORITY=$(echo "$RUN"/rt/.mutter-Xwaylandauth.*)
bash /tmp/jzip.sh "$v" i1 both
trap 'wineserver -k || :; wineserver -w' EXIT
id=$(DISPLAY=$INNER xdotool search --onlyvisible --class 7zfm.exe|head -1)
DISPLAY=$INNER xdotool windowmove "$id" 624 140
sleep .6
DISPLAY=$INNER xwininfo -root -tree|grep '7zfm.exe.*+624+140'
python3 /tmp/jseries.py "$v-i1-zip" "$2" "$COUNT"
