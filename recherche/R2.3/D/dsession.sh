#!/bin/bash
# Dedicated Xvfb display. Each runtime and prefix are disposable lab copies.
set -euo pipefail
v=$1
m=$2
cd /tmp/zipcase
export HOME=/tmp/archios LANG=C.UTF-8 WINEDLLOVERRIDES=mscoree,mshtml=
root=/tmp/wce23/$v
export DISPLAY=:$((90+v)) WINEPREFIX=$root/prefix PATH=$root/wine/bin:/usr/bin:/bin
export RUN=$root/$m
mkdir "$RUN"
exec >"$RUN/session.log" 2>&1
test -e "$root/ready"
test ! -e "$root/active"
touch "$root/active"
mkdir "$RUN"/{archive,physical,wfm,pc,xfe,from}
printf 'ArchiOS R2.2\n' >"$RUN/physical/alpha.txt"
if [[ $m != stock ]]; then printf "ArchiOS distinct input 23\n" >"$RUN/pc/input.txt"; else cp "$RUN/physical/alpha.txt" "$RUN/pc/input.txt"; fi
cp "$RUN/pc/input.txt" "$RUN/from/input.txt"
mkdir "$RUN/pc/Control"
python3 -c 'import zipfile,os
from pathlib import Path
d=Path(os.environ["RUN"])
with zipfile.ZipFile(d/"archive/test.zip","x",zipfile.ZIP_DEFLATED) as f: f.writestr("alpha.txt",b"archive only R2.3-C2\n")'
sha256sum 7z* "$RUN/archive/test.zip" >"$RUN/before.sha"
lib=$root/wine/lib/wine
(cd /tmp/modules/$v/"${m%%-*}";sha256sum -c sha256;cp *.so "$lib/x86_64-unix/";cp *.dll "$lib/x86_64-windows/";cp *.dll "$WINEPREFIX/drive_c/windows/system32/")
source /tmp/display.sh
openbox >"$RUN/openbox.log" 2>&1 &
sleep .7
enable=1
if [[ $m == *-stock* ]];then enable=0;fmdir=/usr/lib/x86_64-linux-gnu;fi
/tmp/dnd-tools/usr/bin/xtrace -n -D ":$((4000+$$))" -o "$RUN/wire.log" -- dbus-run-session -- env LD_LIBRARY_PATH="${fmdir:-/tmp/d1}" WCE_LAB_COPY="$enable" pcmanfm --no-desktop "$RUN/pc" >"$RUN/pc.log" 2>&1 &
wine --version
export WINEDEBUG=+loaddll,+ole,+xdnd,+clipboard
wineserver -p600
wine ./7zFM.exe "Z:${RUN//\//\\}\\physical" >"$RUN/phys.log" 2>&1 &
echo $! >"$RUN/phys.pid"
sleep 2
wine ./7zFM.exe "Z:${RUN//\//\\}\\wfm" >"$RUN/second.log" 2>&1 &
sleep 2
wine ./7zFM.exe "Z:${RUN//\//\\}\\archive\\test.zip" >"$RUN/arc.log" 2>&1 &
sleep 3
xdotool search --onlyvisible --name '.+' getwindowname %@

