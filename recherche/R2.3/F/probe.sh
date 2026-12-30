#!/bin/bash
set -euo pipefail
v=$1
export RUN=/tmp/wce23/$v/fprobe-stock
bash /tmp/dsession.sh "$v" fprobe-stock
cd /tmp/zipcase
for n in 1 2 3;do
    before=$(stat -c %s "$RUN/phys.log")
    python3 sweep.py
    tail -c +$((before+1)) "$RUN/phys.log" | grep 'PROBE target=' >"$RUN/sweep$n.log"
done
bash /tmp/c1collect.sh stop
echo complete
