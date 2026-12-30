#!/bin/bash
set -euo pipefail
cd /tmp/wce23/11/mutterG
export RUN=$PWD DISPLAY=:120
v=$1
variant=$2
export WINEPREFIX=/tmp/wce23/$v/prefix PATH=/tmp/wce23/$v/wine/bin:/usr/bin:/bin
[[ $v == 11 || $v == 12 ]]
shift 2
for mode in "$@";do
  echo "$v $variant $mode"
  bash /tmp/gapp.sh "$v" "$variant" "$mode"
  export XAUTHORITY=$(echo "$RUN"/rt/.mutter-Xwaylandauth.*);DISPLAY=:1 xwininfo -root -tree |grep '7zfm.exe'|head -1;id=$(DISPLAY=:1 xdotool search --onlyvisible --class '7zfm.exe' |head -1);DISPLAY=:1 xdotool windowmove "$id" 624 140;sleep .6; DISPLAY=:1 xwininfo -root -tree |grep '7zfm.exe'|head -1
  d=$v-$variant-$mode
  bash /tmp/gdrag.sh "$d/copy"
  if [[ $mode == both ]]; then
      bash /tmp/gdrag.sh "$d/cancel"
      bash /tmp/gdrag.sh "$d/recover"
  fi
  wineserver -k
  wineserver -w
  echo "done $d"
done
