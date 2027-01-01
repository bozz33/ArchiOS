#!/bin/sh
echo "=== os-release ==="
cat /etc/os-release
echo "=== uname ==="
uname -a
echo "=== efi ==="
echo -n "fw_platform_size="
cat /sys/firmware/efi/fw_platform_size
ls /sys/firmware/efi
echo "=== loginctl ==="
loginctl list-sessions
loginctl show-session 1 -p Name -p Type -p Desktop -p Remote
echo "=== display-manager ==="
systemctl is-active plasmalogin.service
echo "=== processes ==="
ps -eo comm,args | grep -E "kwin_wayland|plasmashell|Xwayland|7zFM" | grep -v grep
echo "=== versions ==="
rpm -q kwin plasma-workspace plasma-desktop plasma-login-manager 2>&1
echo "=== ostree ==="
rpm-ostree status | head -12
echo "=== storage ==="
lsblk -o NAME,SIZE,FSTYPE,MOUNTPOINTS
df -h / /boot /var/home
echo "=== wce doctor ==="
XDG_SESSION_TYPE=wayland WAYLAND_DISPLAY=wayland-1 /var/tmp/wce11/wce --data-dir /var/tmp/wce11/data doctor --json
echo "=== wce list ==="
/var/tmp/wce11/wce --data-dir /var/tmp/wce11/data list --json
echo "=== work files ==="
ls -l /var/tmp/work7 /var/tmp/work7/extract
echo "=== sha256 ==="
sha256sum /var/tmp/work7/extract/hello.txt
echo "=== DONE ==="
