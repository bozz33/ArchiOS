#!/bin/bash
set -euo pipefail
v=$1
export RUN=/tmp/wce23/11/mutterG DISPLAY=:120
export WINEPREFIX=/tmp/wce23/$v/prefix PATH=/tmp/wce23/$v/wine/bin:/usr/bin:/bin
cd "$RUN"
for kind in zip pair;do
  bash /tmp/g$kind.sh "$v" g3 both
  export XAUTHORITY=$(echo "$RUN"/rt/.mutter-Xwaylandauth.*);DISPLAY=:1 xwininfo -root -tree |grep '7zfm.exe'|head -1;id=$(DISPLAY=:1 xdotool search --onlyvisible --class '7zfm.exe' |head -1);DISPLAY=:1 xdotool windowmove "$id" 624 140;sleep .6; DISPLAY=:1 xwininfo -root -tree |grep '7zfm.exe'|head -1
  if [[ $kind == zip ]];then
    bash /tmp/gpd.sh "$v-g3-zip/copy" "$2"
  else
    for action in copy beta-first cancel beta-after;do
      bash /tmp/gpd.sh "$v-g3-pair/$action" "$2"
      sleep .6
    done
  fi
  wineserver -k
  wineserver -w
  echo "done $v $kind"
done
