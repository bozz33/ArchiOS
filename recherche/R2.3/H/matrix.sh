set -eu
for spec in "$@";do
  IFS=- read -r lib variant v kind <<<"$spec"
  pid=$(pgrep -fx "pcmanfm --no-desktop $RUN/pc" || :)
  if [[ -n "$pid" ]];then kill -TERM "$pid";sleep .8;fi
  mkdir "$spec"
  path=/tmp/hfm/$lib
  if [[ $lib == stock ]];then path=/usr/lib/x86_64-linux-gnu;fi
  env -u DISPLAY LD_LIBRARY_PATH="$path" GDK_BACKEND=wayland WAYLAND_DEBUG=client dbus-run-session -- pcmanfm --no-desktop "$RUN/pc" >"$spec/pc.log" 2>&1 &
  sleep 3
  pid=$(pgrep -fx "pcmanfm --no-desktop $RUN/pc")
  grep libfm-gtk3 /proc/$pid/maps >"$spec/maps"
  xdotool windowfocus 0x200004;function shift_window(){ xdotool mousemove "$1" "$2";sleep .25;xdotool mousedown 1;sleep .25;xdotool mousemove "$(($1+20))" "$2";sleep .25;xdotool mousemove "$3" "$2";sleep .4;xdotool mouseup 1;sleep .6;};shift_window 615 135 235;xdotool mousemove 1100 450 click 1;sleep .4;true
  bash /tmp/hsafe.sh "$v" "$spec/pc.log" "$variant" "$kind" >"$spec/run.log" 2>&1
  mv "$v-$variant-$kind" "$spec/data"
  kill -0 "$pid" && echo alive >"$spec/end"
  echo "done $spec"
done
