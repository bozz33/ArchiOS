#!/bin/sh
set -eu
for f in /etc/fstab /sysroot/ostree/deploy/fedora/deploy/*.0/etc/fstab; do
  [ -f "$f" ] || continue
  echo "=== $f ==="
  cat "$f"
  if grep -q ' / btrfs subvol=root' "$f"; then
    sed -i.bak '/ \/ btrfs subvol=root/d' "$f"
    echo "FIXED $f"
  fi
done
