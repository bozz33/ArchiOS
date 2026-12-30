#!/bin/bash
# Execute as lab user while 7zFM is running.
set -euo pipefail
cd "$RUN"
pid=$(cat phys.pid)
awk '/winex11.so$|win32u.so$|ole32.dll$|user32.dll$/ {print $6}' "/proc/$pid/maps" | sort -u >mapped
test "$(wc -l <mapped)" = 4
while read -r binary; do sha256sum "$binary"; done <mapped >loaded.sha
sha256sum archive/test.zip physical/alpha.txt pc/input.txt >after.sha
for f in runs/*; do
    if [ -f "$f/record.json" ]; then
        grep -hE 'trace:ole:DoDragDrop |trace:ole:IDataObject_GetData_Proxy |:drag_drop_drop |ClientMessage.*Xdnd(Drop|Finished)' "$f"/*.log >"$f/extract.txt" || :
    fi
done
if [ "${1:-}" = stop ]; then
    wineserver -k || :
    timeout 20 wineserver -w
    kill "$(cat xpid)"
    sleep 1
    unlink ../active
fi
