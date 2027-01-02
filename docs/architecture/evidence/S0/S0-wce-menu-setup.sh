#!/bin/sh
set -eu
chown -R archios:archios /var/tmp/wce11/data
install -d -o archios -g archios /var/home/archios/.local/share/applications
cat > /var/home/archios/.local/share/applications/wce-7zip.desktop <<'EOF'
[Desktop Entry]
Type=Application
Name=7-Zip (WCE)
Comment=7-Zip File Manager via WCE Wine runtime
Exec=/var/tmp/wce11/wce --data-dir /var/tmp/wce11/data run 7zip --exe "C:/Program Files/7-Zip/7zFM.exe"
Icon=org.kde.ark
Terminal=false
Categories=Utility;Archiver;
StartupNotify=true
EOF
chown archios:archios /var/home/archios/.local/share/applications/wce-7zip.desktop
ls -la /var/home/archios/.local/share/applications/
