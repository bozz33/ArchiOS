#version=F45
text
lang en_US.UTF-8
keyboard us
timezone UTC --utc
network --bootproto=dhcp --device=link --hostname=archios-lab
rootpw --plaintext archios
user --name=archios --groups=wheel --plaintext --password=archios
clearpart --all --initlabel --drives=vda
autopart --type=btrfs
ostreesetup --osname=fedora --url=file:///ostree/repo --ref=fedora/45/x86_64/kinoite --remote=fedora --nogpg
reboot --eject
