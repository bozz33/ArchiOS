# S0-02 à S0-04 — Démarrage UEFI, installation et Plasma Wayland de Fedora Kinoite 45 en VM

**Date :** 2027-01-01  
**Statut :** **PASS en VM UEFI QEMU/OVMF (TCG)** pour S0-01 (provenance), S0-02 (boot UEFI), S0-03
(installation sur disque virtuel), S0-04 (session KDE Plasma/KWin Wayland), S0-11 et S0-12 (WCE +
Wine 11 + 7-Zip sous KWin/XWayland), et **S0-06 à S0-08** (mise à jour `rpm-ostree`, rollback,
persistance `/home`/`/var`/préfixe WCE), ainsi que le compte normal `archios` et le lancement
de `7zFM.exe` en CLI puis depuis le menu Plasma (voir
[S0-user-account-plasma-7zip.md](S0-user-account-plasma-7zip.md)). S0-05 est **partiel** ;
S0-09 et S0-10 restent ouverts. Aucune image ArchiOS S1 propre n'est encore construite ; il s'agit de
l'image **Fedora Kinoite 45 d'origine** installée en laboratoire.

## 1. Environnement de la VM

| Élément | Valeur |
|---|---|
| Hôte | Windows 11 + Docker Desktop, 6 vCPU / 6 Go RAM |
| Hyperviseur | QEMU `10.0.13` (Debian 13), **TCG** (`thread=multi`, pas de KVM) |
| Firmware | OVMF `OVMF_CODE_4M.fd` / `OVMF_VARS_4M.fd` (UEFI x86-64) |
| Machine | `q35`, 3 072 Mo RAM, 4 vCPU, VGA std, réseau user-mode |
| Disque | `vda` qcow2 16 G (vide avant installation), image ISO sur `sr0` |
| Image | `Fedora-Kinoite-Installer-45-1.4.x86_64.iso`, SHA-256 `85a5fb08…881e5` |
| Volume kickstart | `vdb` FAT 16 Mo, label `OEMDRV`, fichier `ks.cfg` |

L'ISO et le disque virtuel restent **hors du dépôt** (laboratoire). L'ISO a été déplacée vers
`C:\Users\BOZZ\ArchiOS-artifacts\` pour préserver de l'espace sur D:.

## 2. Provenance et signature (S0-01)

- Taille et SHA-256 de l'ISO téléchargée conformes au fichier `CHECKSUM` officiel archivé :
  [Fedora-Kinoite-45-1.4-x86_64-CHECKSUM](Fedora-Kinoite-45-1.4-x86_64-CHECKSUM).
- **Signature PGP vérifiée** : `Good signature` de `Fedora (45) <fedora-45-primary@fedoraproject.org>`,
  clé RSA `4F50A6114CD5C6976A7F1179655A4B02F577861E` (empreinte
  `4F50 A611 4CD5 C697 6A7F 1179 655A 4B02 F577 861E`).
- La même empreinte a été retrouvée sur la clé extraite de l'image officielle `fedora:45`
  (`fedora-gpg-keys-45-1`) et sur deux keyservers indépendants (`keys.openpgp.org`,
  `keyserver.ubuntu.com`). Transcription :
  [S0-pgp-checksum-verification.txt](evidence/S0/S0-pgp-checksum-verification.txt).
- Limite : la confiance de la clé n'est pas ancrée par une toile de confiance locale ; elle est
  établie par la concordance des empreintes entre plusieurs canaux.

## 3. Démarrage UEFI et installation (S0-02/S0-03)

- OVMF charge GRUB 2.12 (`01-grub-uefi.png`), le noyau `7.2.11-300.fc45.x86_64` démarre,
  Anaconda `45.30-1.fc45` est lancé.
- Kickstart non interactif : [S0-vm-kickstart.ks](evidence/S0/S0-vm-kickstart.ks)
  (`clearpart --drives=vda`, `autopart --type=btrfs`,
  `ostreesetup --osname=fedora --url=file:///ostree/repo --ref=fedora/45/x86_64/kinoite
  --remote=fedora --nogpg`, utilisateur `archios` et mot de passe de laboratoire).
- Installation : déploiement OSTree `fedora/45/x86_64/kinoite` (commit
  `e1cf7c36c2b4bb71f9cb408132b85635f3db3d4ee38eb4725e8b1f7c0227dfea`, signature GPG valide par
  la même clé Fedora 45), installation des Flatpaks KDE par défaut, chargeur d'amorçage et
  initramfs (`02-kickstart-storage.png`, `03-kickstart-deployment.png`).
- Disque installé : `vda1` 600 Mo vfat `/boot/efi`, `vda2` 2 Go ext4 `/boot`, `vda3` 13,4 Go btrfs
  monté sur `/var/home`, `/var`, `/etc`, `/sysroot`.
- Redémarrage sur le disque (sans ISO ni OEMDRV) : le système installé démarre en UEFI
  (`fw_platform_size=64`, `/sys/firmware/efi` présent : `efivars`, `runtime-map`, `systab`, etc.).
- Système : **Fedora Linux 45.1.4 (Kinoite)**, `VARIANT_ID=kinoite`, support jusqu'au
  2027-11-24, noyau `7.2.11-300.fc45.x86_64`, `rpm-ostree status` : déploiement idle signé.

## 4. Session KDE Plasma / KWin Wayland (S0-04)

Relevé dans le système installé après redémarrage :

- `loginctl` : session 1, utilisateur `plasma-setup` (écran d'accueil Plasma), `Desktop=KDE`,
  `Type=wayland`, `Remote=no`, sur `tty1`.
- `plasmalogin.service` (Plasma Login Manager) actif.
- Processus : `kwin_wayland --wayland-fd 7 --socket wayland-1 --xwayland-fd 8 --xwayland-fd 9
  --xwayland-display :0 … --xwayland-xauthority /run/user/967/xauth_UjiNiQ`, `plasmashell
  --no-respawn`, `Xwayland :0 -rootless`.
- Paquets : `kwin-6.8.1-2.fc45`, `plasma-workspace-6.8.1-3.fc45`,
  `plasma-desktop-6.8.1-1.fc45`, `plasma-login-manager-6.8.1-1.fc45`.
- Capture du bureau Plasma : `04-plasma-kwin-wayland.png` (écran d'accueil « Welcome to Plasma
  Desktop / Begin Setup » de la configuration initiale Kinoite).

**Limite lors de cette première campagne :** la session observée était la session de première
configuration `plasma-setup`. Elle a été complétée ensuite : le compte normal `archios` a été
connecté via Plasma Login Manager en session Wayland avec bureau complet (panneau, lanceur,
zone de notification), voir [S0-user-account-plasma-7zip.md](S0-user-account-plasma-7zip.md).
L'assistant graphique de premier démarrage n'a pas été parcouru (fichier drapeau
`/etc/plasma-setup-done` posé en laboratoire).

## 5. WCE + Wine 11.0 + 7-Zip dans Kinoite/KWin (S0-11/S0-12)

Le binaire `wce` (compilé depuis `main`), le manifeste et l'arbre runtime Wine 11.0 déjà qualifié
ont été transférés dans la VM par HTTP local (10.0.2.2:8000) puis importés localement.

| Étape | Résultat dans la VM Kinoite 45.1.4 |
|---|---|
| `wce --version` | `wce 0.1.0` |
| `wce runtime import` | PASS — 1 430 fichiers, 12 liens, 888 302 480 octets, `verified: true` |
| `wce runtime select wine wine-11.0-x86_64 --allow-experimental` | PASS |
| `wce doctor --json` | `ok: true`, 6 PASS / 4 WARN / 0 FAIL ; **`host.os` PASS « Fedora Linux 45.1.4 (Kinoite) (Fedora Kinoite, référence S0/S1) »**, `host.session` PASS Wayland (variables de la session active injectées au shell root), `runtime.wine` vérifié (expérimental), `apps.profiles` 1 application cohérente |
| `wce install 7z2602-x64.exe --id 7zip --name 7-Zip --allow-experimental -- /S` | PASS — SHA-256 installateur `6745fa76…2ef0`, état `installed`, code 0, préfixe `prefixes/7zip` |
| `wce run 7zip --exe .../7z.exe --` | 7-Zip 26.02 (x64) 2026-06-25 s'exécute sous Wine 11 avec `DISPLAY=:0` (XWayland) |
| Création archive | `Everything is Ok`, archive `archive.7z` de 147 octets |
| Extraction + test | `Everything is Ok`, taille 21 octets |
| SHA-256 du fichier extrait | `8c16e0361e5c4ddd40eeaa88d41f26ea94b10d4bd96e6c63b107cc0d29d16fe2`, identique au fichier source |
| `7zFM.exe` | processus `7zFM.exe` lancé par WCE (`C:/Program Files/7-Zip/7zFM.exe`) connecté à XWayland `:0` ; fenêtre vérifiée visuellement ensuite dans la session `archios`, et lancement depuis le menu Plasma validé avec une entrée `.desktop` de laboratoire (voir [S0-user-account-plasma-7zip.md](S0-user-account-plasma-7zip.md)) |
| Persistance après `poweroff` puis redémarrage disque | PASS — `wce list` montre toujours `7zip` `installed`, SHA-256 archive `68cdefd6…e794` et fichier extrait `8c16e036…16fe2` inchangés, session `Desktop=KDE`, `Type=wayland` de retour |

**Artefact de test :** la saisie clavier QMP a produit des `|` au lieu de `\` dans le champ
`executable` enregistré (`C:|Program Files|7-Zip|7z.exe`) ; l'exécution a donc utilisé la
surcharge `--exe "C:/Program Files/7-Zip/7z.exe"`. C'est une limite de l'automatisation de test,
pas du contrôleur ; une installation réelle via interface utilisateur enregistre le chemin exact.

Journaux et scripts :

- [S0-vm-report.sh](evidence/S0/S0-vm-report.sh) — script de relevé exécuté dans la VM ;
- [S0-vm-reboot-persistence.txt](evidence/S0/S0-vm-reboot-persistence.txt) — relevé après redémarrage ;
- captures : [01-grub-uefi.png](evidence/S0/01-grub-uefi.png),
  [02-kickstart-storage.png](evidence/S0/02-kickstart-storage.png),
  [03-kickstart-deployment.png](evidence/S0/03-kickstart-deployment.png),
  [04-plasma-kwin-wayland.png](evidence/S0/04-plasma-kwin-wayland.png).

## 6. Ce qui reste ouvert

- **S0-05 partiel** : réseau DHCP + HTTP et système de fichiers btrfs vérifiés ; audio, clavier
  AZERTY, HiDPI et périphériques non testés.
- **S0-06/S0-07/S0-08** : validés ensuite en VM — mise à jour `45.1.4` → `45.20270102.0`,
  rollback vers `45.1.4`, persistance `/home`, `/var` et préfixe WCE ; voir
  [S0-06-07-08-update-rollback.md](S0-06-07-08-update-rollback.md) pour les deux réserves
  (agrandissement du disque virtuel et entrée racine fstab retirée pour composefs).
- **S0-09** : `/dev/ntsync` absent ; GPU/Vulkan non exposés (VGA QEMU std, TCG).
- **S0-10** : aucun test négatif de permissions/confinement/journalisation.
- **Non testé** : Secure Boot OVMF, matériel physique, performances (TCG très lent), audio,
  impression, multi-écran, parcours de l'assistant graphique de premier démarrage Plasma
  (contourné par le fichier drapeau de laboratoire).
- **Aucune ISO ArchiOS S1 personnalisée** n'est produite : l'image installée est la Kinoite 45
  officielle ; WCE y est copié dans `/var/tmp/wce11` à des fins de laboratoire.
