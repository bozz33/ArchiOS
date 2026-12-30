#!/bin/bash
set -euo pipefail
v=$1
shift
for m in "$@"; do
    bash /tmp/dsession.sh "$v" "$m"
    export RUN=/tmp/wce23/$v/$m
    bash /tmp/campaign.sh >"$RUN/actions" 2>&1
    bash /tmp/c1collect.sh stop
    if [[ -f $RUN/wpid ]];then kill "$(cat "$RUN/wpid")";fi
    echo "$m finished"
done
