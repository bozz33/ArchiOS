#!/bin/bash
set -euo pipefail
v=$1
export RUN=/tmp/wce23/11/mutterH DISPLAY=:120
export WINEPREFIX=/tmp/wce23/$v/prefix PATH=/tmp/wce23/$v/wine/bin:/usr/bin:/bin
cd "$RUN"
for kind in ${4:-pair};do
  bash /tmp/h$kind.sh "$v" $3 both
  export XAUTHORITY=$(echo "$RUN"/rt/.mutter-Xwaylandauth.*);DISPLAY=:0 xwininfo -root -tree |grep '7zfm.exe'|head -1;id=$(DISPLAY=:0 xdotool search --onlyvisible --class '7zfm.exe' |head -1);DISPLAY=:0 xdotool windowmove "$id" 624 140;sleep .6; DISPLAY=:0 xwininfo -root -tree |grep '7zfm.exe'|head -1
  if [[ $kind == zip ]];then
    bash /tmp/hpair-drag.sh "$v-$3-zip/copy" "$2"
  else
    actions="cancel beta-after"
    if [[ $2 == fixed-h2-* ]];then actions="$actions copy beta-first repeat-cancel beta-repeat";fi
    for action in $actions;do
      bash /tmp/hpair-drag.sh "$v-$3-pair/$action" "$2"
      sleep .6
    done
  fi
  wineserver -k
  wineserver -w
  echo "done $v $kind"
done
