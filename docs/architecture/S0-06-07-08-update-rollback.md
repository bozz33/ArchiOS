# S0-06, S0-07 et S0-08 — Mise à jour rpm-ostree, rollback et persistance en VM Kinoite 45

**Date :** 2027-01-02  
**Statut :** **PASS en VM UEFI QEMU/OVMF (TCG)** pour S0-06 (mise à jour OSTree et redémarrage),
S0-07 (retour au déploiement précédent) et S0-08 (persistance de `/home`, `/var` et du préfixe WCE
à travers mise à jour et rollback), **avec deux réserves de laboratoire documentées** : le disque
virtuel a dû être agrandi avant la mise à jour, et le fichier `/etc/fstab` généré par le kickstart
de laboratoire a dû être corrigé pour démarrer le nouveau déploiement composefs (voir §4 et §7).
La VM est l'image **Fedora Kinoite 45 officielle** installée en laboratoire, pas une ISO S1.

## 1. Environnement et état initial

| Élément | Valeur |
|---|---|
| VM | QEMU `10.0.13`, OVMF 4M, `q35`, 3 072 Mo, 4 vCPU, TCG, VGA std, réseau user-mode |
| Disque | `vda` qcow2, agrandi de 16 G à **22 G** pendant la campagne (§3) |
| Déploiement initial | Fedora Kinoite **45.1.4** (`2026-10-28T19:34:14Z`), commit `e1cf7c36c2b4bb71f9cb408132b85635f3db3d4ee38eb4725e8b1f7c0227dfea` |
| Noyau initial | `7.2.11-300.fc45.x86_64` |
| Données WCE | Store `/var/tmp/wce11/data`, application `7zip` (`7-Zip 26.02`, installation Wine 11.0) |
| Archive / extraction | `/var/tmp/work7/archive.7z`, `/var/tmp/work7/extract/hello.txt` |
| Espace libre avant upgrade | insuffisant pour `rpm-ostree upgrade` (`min-free-space-percent '3%'`) |

## 2. Empreintes relevées avant mise à jour

| Fichier | SHA-256 |
|---|---|
| `archive.7z` | `68cdefd6a53c4868a67c3a6ad94fee0d3c6004c9a88d38700a1ebe10ae17e794` |
| `extract/hello.txt` | `8c16e0361e5c4ddd40eeaa88d41f26ea94b10d4bd96e6c63b107cc0d29d16fe2` |
| Préfixe WCE `7z.exe` | `83967f1b02b43c4efeda302795722c809e0e81b8307de73558d10484d5676a7d` |

Le préfixe `7z.exe` est le fichier
`/var/tmp/wce11/data/prefixes/7zip/drive_c/Program Files/7-Zip/7z.exe`.

## 3. Agrandissement du disque virtuel (réserve de laboratoire)

La première tentative de `rpm-ostree upgrade` a échoué proprement sur
`min-free-space-percent '3%' would be exceeded` : le runtime Wine 11 (≈ 888 Mo) et les Flatpaks
KDE occupaient déjà une part importante de `vda3` (13,4 G utiles sur 16 G). Aucune donnée n'a été
supprimée ; le disque virtuel a été agrandi hors VM, sans toucher au disque de l'hôte :

1. `qemu-img resize /vm/disk.qcow2 22G` ;
2. sauvegarde de la table GPT déplacée en fin de disque (`sfdisk --relocate gpt-bak-std /dev/vda`) ;
3. extension de `vda3` jusqu'à la nouvelle fin de disque (`sfdisk -N 3`), relecture noyau
   (`partx -u /dev/vda`) ;
4. `btrfs filesystem resize max /var/home` → système de fichiers Btrfs porté à **20 G**, environ
   **9,1 G libres**.

Ce n'est pas un échec de S0-06 mais un constat de dimensionnement : l'espace pour deux
déploiements OSTree + staging doit être prévu dans le partitionnement S1 (et dans le kickstart de
laboratoire), sans quoi la mise à jour est refusée avant tout téléchargement.

## 4. S0-06 — Mise à jour puis redémarrage sur le nouveau déploiement

### Mise à jour

`rpm-ostree upgrade` a téléchargé et étagé le déploiement :

| Élément | Valeur |
|---|---|
| Version | **45.20270102.0** (`2027-01-02T00:37:33Z`) |
| Commit | `e59da33e6128463beaf4365940b02e2d2f5cb6a4d039633e6ed70b3545a26864` |
| Signature GPG | valide, clé `4F50A6114CD5C6976A7F1179655A4B02F577861E` |
| Différence paquets | 766 mis à jour, 15 supprimés, 10 ajoutés |
| Téléchargement / écriture | 1 770 883 Kio écrits, 4 171 objets métadonnées, 26 168 objets contenu |
| Noyau du déploiement | `7.3.11-300.fc45.x86_64` |

`rpm-ostree status` liste alors l'ancien `45.1.4` en déploiement de rollback et le nouveau
`45.20270102.0` prêt au redémarrage (capture `07-upgrade-package-diff.png`).

### Incident au premier démarrage et correction

Le premier démarrage du nouveau déploiement a échoué en mode urgente :

- `systemd-remount-fs` échoue avec
  `mount: /: fsconfig() failed: overlay: No changes allowed in reconfigure` ;
- `/var` n'est pas monté et le système tombe en `emergency mode`.

Cause : le fichier `/etc/fstab` généré par le kickstart de laboratoire contenait la ligne racine
`UUID=ae5765df… / btrfs subvol=root,compress=zstd:1,ro 0 0`. Le nouveau déploiement (noyau
`7.3.11`) utilise une racine **composefs** montée en overlay ; la tentative de remontage de `/`
selon cette entrée fstab est incompatible. L'ancien déploiement `45.1.4` n'utilise pas ce mécanisme
et reste démarrable.

Correction appliquée dans la VM de laboratoire :

1. suppression de la ligne racine de `/etc/fstab` (le montage racine est géré par ostree/composefs,
   pas par fstab) ;
2. `rpm-ostree cleanup -p` pour retirer le déploiement en attente dont `/etc` est en lecture seule ;
3. `rpm-ostree upgrade` pour ré-étager avec les objets déjà en cache (aucun contenu retéléchargé) ;
4. vérification que le `/etc/fstab` du déploiement étagé ne contient plus `subvol=root` ;
5. redémarrage sur le nouveau déploiement.

Le script de diagnostic/essai est conservé ([S0-fix-fstab.sh](evidence/S0/S0-fix-fstab.sh)) ; la
modification directe des fichiers d'un déploiement composefs étagé n'est pas possible, d'où le
ré-étagement. C'est un **résultat de qualification à retenir pour S1** : le kickstart de
laboratoire (et toute génération d'image) ne doit pas réintroduire d'entrée fstab racine
incompatible avec composefs. La correction porte sur la configuration de laboratoire, pas sur une
désactivation de sécurité (Secure Boot/LSM inchangés).

### Vérifications après redémarrage

Relevé final ([S0-vm-update-rollback-report.txt](evidence/S0/S0-vm-update-rollback-report.txt)) :

- déploiement actif `45.20270102.0` (commit `e59da33e…a26864`), signature GPG valide ;
- noyau `7.3.11-300.fc45.x86_64` ;
- session `Desktop=KDE`, `Type=wayland` ;
- `wce list` : application `7zip` toujours `installed`, runtime `wine-11.0-x86_64` ;
- SHA-256 de `archive.7z`, `extract/hello.txt` et du préfixe `7z.exe` inchangés par rapport au §2 ;
- capture du bureau Plasma sur le nouveau déploiement : `05-plasma-after-upgrade.png`.

## 5. S0-07 — Rollback vers le déploiement précédent

`rpm-ostree rollback` a remis `45.1.4` en premier déploiement (échange du bootloader, 766 paquets
rétrogradés, 10 supprimés, 15 ajoutés, dont le paquet système `7zip` 26.07 → 26.03). Après
redémarrage :

- déploiement actif **45.1.4** (commit `e1cf7c36…27dfea`), signature GPG valide ;
- noyau `7.2.11-300.fc45.x86_64` ;
- session `Desktop=KDE`, `Type=wayland` (capture `06-plasma-after-rollback.png`) ;
- `wce list` : application `7zip` toujours `installed` ;
- SHA-256 de l'archive, du fichier extrait et du préfixe `7z.exe` inchangés.

Le paquet système `7zip` a bien changé de version avec le rollback, ce qui confirme que le
déploiement a réellement basculé, tandis que l'application 7-Zip 26.02 gérée par WCE dans son
préfixe Wine est restée intacte.

## 6. S0-08 — Persistance `/home`, `/var` et préfixe WCE à travers update et rollback

Pour distinguer les données propres à un déploiement des données persistantes, un fichier
témoin a été créé dans `/home/archios` :

- `/home/archios/s0-home.txt` :
  `f09051344582f91ef53c1b8f79a3fa4131af50774e11cf3af405e3331770ea25`.

Un second `rpm-ostree rollback` (depuis `45.1.4` vers `45.20270102.0`) a rebasculé sur le
déploiement mis à jour, suivi d'un redémarrage. Le relevé final dans la VM (rapport joint) montre :

| Donnée | Emplacement | Empreinte après upgrade + rollback + retour | Résultat |
|---|---|---|---|
| Fichier utilisateur | `/home/archios/s0-home.txt` | `f09051344582f91ef53c1b8f79a3fa4131af50774e11cf3af405e3331770ea25` | inchangé |
| Binaire du préfixe WCE | `/var/tmp/wce11/data/prefixes/7zip/drive_c/Program Files/7-Zip/7z.exe` | `83967f1b02b43c4efeda302795722c809e0e81b8307de73558d10484d5676a7d` | inchangé |
| Archive WCE | `/var/tmp/work7/archive.7z` | `68cdefd6a53c4868a67c3a6ad94fee0d3c6004c9a88d38700a1ebe10ae17e794` | inchangé |
| Fichier extrait | `/var/tmp/work7/extract/hello.txt` | `8c16e0361e5c4ddd40eeaa88d41f26ea94b10d4bd96e6c63b107cc0d29d16fe2` | inchangé |
| État WCE | `wce list` | `7zip` `installed`, runtime `wine-11.0-x86_64` | inchangé |

Le stockage WCE étant dans `/var/tmp` (emplacement de laboratoire, hors `/usr` et hors racine
ostree), il persiste à travers les bascules de déploiement ; `/home` est également préservé.
La VM a ensuite été arrêtée proprement, laissant `45.20270102.0` comme déploiement actif et
`45.1.4` comme déploiement de rollback.

## 7. Limites et enseignements

- **Réserve fstab/composefs** : sans suppression de l'entrée racine btrfs du fstab de laboratoire,
  le déploiement `45.20270102.0` ne démarre pas. La configuration S1/kickstart devra être corrigée
  et le scénario rejoué sur une VM vierge avant de considérer S0-06 sans réserve.
- **Réserve de dimensionnement** : un disque de 16 G ne suffit pas pour deux déploiements avec
  WCE/Wine et les Flatpaks ; 22 G virtuels ont été nécessaires (20 G Btrfs).
- **Rollback logiciel, pas sauvegarde** : `rpm-ostree rollback` restaure le déploiement système,
  pas `/home`, `/var` ni les préfixes ; leur conservation a été vérifiée ici, mais une sauvegarde
  reste nécessaire en production.
- **Périmètre** : VM TCG uniquement, sans Secure Boot, sans matériel physique ; une seule
  paire de déploiements testée. Le déploiement actif final est `45.20270102.0` (daté du
  2027-01-02), l'image d'installation d'origine reste `45.1.4`.
- **Complété depuis** : le compte normal `archios` et la vérification visuelle de `7zFM.exe`
  / lancement depuis le menu Plasma ont été validés dans
  [S0-user-account-plasma-7zip.md](S0-user-account-plasma-7zip.md). Restent ouverts S0-05
  (audio/AZERTY/HiDPI), S0-09 (NTSYNC/GPU/Vulkan), S0-10 (confinement) et l'image S1.

## 8. Preuves dans le dépôt

- [S0-vm-update-rollback-report.txt](evidence/S0/S0-vm-update-rollback-report.txt) — relevé final
  dans la VM (déploiements, noyau, session, SHA-256, `wce list` JSON) ;
- [S0-fix-fstab.sh](evidence/S0/S0-fix-fstab.sh) — script de diagnostic fstab ;
- [05-plasma-after-upgrade.png](evidence/S0/05-plasma-after-upgrade.png) — bureau Plasma après
  redémarrage sur `45.20270102.0` ;
- [06-plasma-after-rollback.png](evidence/S0/06-plasma-after-rollback.png) — bureau Plasma après
  rollback sur `45.1.4` ;
- [07-upgrade-package-diff.png](evidence/S0/07-upgrade-package-diff.png) — sortie de mise à jour
  `rpm-ostree` (différentiel de paquets, redémarrage requis).
