set -eu
o=$RUN/$1
mkdir "$o"
test ! -e pc/alpha.txt
phys=$RUN/${1%/*}/phys.log
offset=$(stat -c %s "$phys")
stat -c %s "${2:-pc2.log}" >"$o/pc.offset"
export XAUTHORITY=$(echo "$RUN"/rt/.mutter-Xwaylandauth.*)
DISPLAY=:1 xwininfo -root -tree >"$o/start"
grep -q '7zfm.exe.*+624+140' "$o/start"
y=263;if [[ $1 == *beta* ]]; then y=280;fi
xdotool mousemove 780 305;sleep .35;xdotool mousemove 645 "$y";sleep .5
xdotool mousedown 1;sleep .25
for x in 663 715 752 677 624 595 523 467 380 305;do xdotool mousemove $x $((338-x/10));sleep .16;done
sleep .3
DISPLAY=:1 xwininfo -root -tree >"$o/hover"
if [[ $1 == *cancel ]];then xdotool key Escape;sleep .4;fi
xdotool mouseup 1;sleep 1
tail -c +$(($(cat "$o/pc.offset")+1)) "${2:-pc2.log}" >"$o/wayland.log"
tail -c +$((offset+1)) "$phys" >"$o/wine.log"
DISPLAY=:1 python3 /tmp/gowner.py >"$o/owner"
sha256sum physical/alpha.txt >"$o/source.sha"
for f in pc/*.txt;do if test -f "$f";then sha256sum "$f";mv "$f" "$o/";fi;done
grep -E 'wl_data_device.*(enter|drop)|receive\(|finish\(' "$o/wayland.log"|tail -6|cut -c1-130
