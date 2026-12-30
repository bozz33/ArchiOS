set -eu
cd "$RUN"
for act in cancel beta; do
  x=1008
  if [[ $act == beta ]];then x=1103;fi
  xdotool mousemove 1100 450 click 1;sleep .35;xdotool mousemove "$x" 300;sleep .5;xdotool keydown Control_L mousedown 1;sleep .25
  for x in 985 905 812 720 610 500 430 370 310;do xdotool mousemove $x 313;sleep .18;done
  sleep .4
  if [[ $act == cancel ]];then xdotool key Escape;sleep .4;fi
  xdotool mouseup 1 keyup Control_L;sleep 1
  ls pc >"$act.files"
done
sha256sum physical/*.txt pc/*.txt
