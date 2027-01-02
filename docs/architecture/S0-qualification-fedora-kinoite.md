# S0 — Qualification de la base du premier ArchiOS

**Date :** 31 décembre 2026, bilan VM au 2 janvier 2027. **Statut :** **S0-01 à S0-08, S0-11 et S0-12 PASS en VM UEFI QEMU/OVMF** avec Fedora Kinoite 45, session KDE Plasma/KWin Wayland, WCE + Wine 11 + 7-Zip sous XWayland, puis mise à jour `rpm-ostree`, rollback et persistance `/home`/`/var`/préfixe WCE vérifiés, compte normal `archios` connecté au bureau Plasma Wayland et `7zFM.exe` lancé en CLI puis depuis le menu Plasma (entrée `.desktop` de laboratoire) (voir [S0-02-uefi-vm-kinoite.md](S0-02-uefi-vm-kinoite.md), [S0-06-07-08-update-rollback.md](S0-06-07-08-update-rollback.md) et [S0-user-account-plasma-7zip.md](S0-user-account-plasma-7zip.md)) ; S0-05 partiel ; S0-09 et S0-10 ouverts ; **aucune ISO ArchiOS S1 construite**.

## But

Construire d'abord un système de laboratoire **x86-64 UEFI** à partir de **Fedora Kinoite 45 + KDE Plasma/KWin/Wayland**, sans fork de noyau. openKylin 3.0 SP1 est la base concurrente, Ubuntu 26.04 LTS la référence matérielle de repli. ARM64 est reporté. La décision finale dépend de mesures, non de la seule recherche documentaire.

Sources projet : [ADR-0001](ADR-0001-architecture-systeme.md), [R0.7](https://github.com/bozz33/ArchiOS/blob/recherche/recherche/R0.7/WCE_Recherche_R0.7_Socle_Linux_Securite_Mises_a_jour_2026-12-28.md), [WCE W1.2](../wce/ETAT_AVANCEMENT_2026-12-31.md), [Preuve W1.1 Wine 11.0](../wce/W1.1-WINE-11.0.md).

## Préparation des images

1. Choisir les images **x86-64** officielles et leurs éditions exactes. Télécharger depuis le distributeur, sans miroir inconnu.
2. Enregistrer URL d'origine, nom, version, date de build, taille, SHA-256 et, si disponible, signature GPG vérifiée avec clé récupérée indépendamment. Un SHA téléchargé du même serveur n'est **pas** une authentification.
3. N'ajouter ni ISO Fedora modifiée ni binaire tiers ni identifiants/secrets au dépôt. Conserver les artefacts volumineux dans le laboratoire et ne publier que les manifestes et traces expurgés.
4. Épingler QEMU/OVMF, CPU, RAM, disque, contrôleur graphique virtuel, réseau, firmware, kernel, Mesa, KWin, rpm-ostree ; ne pas comparer deux systèmes avec des configurations différentes.

### Référence d'image Fedora Kinoite 45 pour le laboratoire (S0-01 validé)

| Élément | Valeur relevée le 2026-12-31 |
|---|---|
| Image | `Fedora-Kinoite-Installer-45-1.4.x86_64.iso` |
| Compose | `Fedora-45-20261028.1` |
| URL | `https://dl.fedoraproject.org/pub/fedora/linux/releases/45/Kinoite/x86_64/iso/Fedora-Kinoite-Installer-45-1.4.x86_64.iso` |
| Taille | 3 671 287 808 octets |
| SHA-256 officiel | `85a5fb08291c79d33b074126e9f7f2a8e79730a0782903bb590e8f8b4cf881e5` |
| Somme signée | `Fedora-Kinoite-45-1.4-x86_64-CHECKSUM` (PGP, même serveur) |

L'ISO a été téléchargée dans le laboratoire (hors dépôt Git) ; sa taille (3 671 287 808 octets) et
son SHA-256 calculé localement (`85a5fb08…881e5`) correspondent à la ligne du CHECKSUM officiel.
Le fichier CHECKSUM d'origine est archivé dans
[`Fedora-Kinoite-45-1.4-x86_64-CHECKSUM`](Fedora-Kinoite-45-1.4-x86_64-CHECKSUM). **La signature
PGP a été vérifiée** (`Good signature`, clé `4F50A6114CD5C6976A7F1179655A4B02F577861E`, empreinte
retrouvée sur l'image `fedora:45` et deux keyservers indépendants) ; transcription :
[`S0-pgp-checksum-verification.txt`](evidence/S0/S0-pgp-checksum-verification.txt). L'ISO a été
démarrée en VM UEFI et installée sur disque virtuel (S0-02/S0-03).

## Matrice d'admission S0 (état au 2 janvier 2027)

| ID | Vérification | Preuve exigée |
|---|---|---|
| S0-01 | Provenance de l'image x86-64 et empreinte | Image, signature / limites, version, SHA-256 |
| S0-02 | Boot UEFI en VM vierge | Journal, capture et version OVMF |
| S0-03 | Installation sur disque virtuel vierge | Logs, partitions et redémarrage |
| S0-04 | Session KDE Plasma / KWin Wayland | Variables de session, versions et capture |
| S0-05 | Audio, réseau, fichiers, clavier AZERTY, HiDPI | Scénarios et résultats PASS/FAIL |
| S0-06 | Mise à jour OSTree/rpm-ostree puis redémarrage | Déploiements avant/après et logs |
| S0-07 | Retour au déploiement précédent | Version, sauvegarde des fichiers et contrôle de rollback |
| S0-08 | Persistance /home, /var et préfixes WCE simulés | Fichiers SHA-256 inchangés |
| S0-09 | Exposition de NTSYNC / GPU / Vulkan | Inventaire réel, sans déduire fonctionnement de la présence |
| S0-10 | Contrôle droits, confinement et journaux | Tests négatifs pour chemins, sockets, permissions |
| S0-11 | Wine 11 x64 en environnement Fedora | Lancement `wine cmd /c echo` et intégrité |
| S0-12 | 7-Zip 26.02 via WCE, CLI, puis depuis Plasma | Installer, créer/extraire, hash, fermeture, relance |

**Admission S0 :** S0-01 à S0-08 documentés sans échec bloquant. **S1 / WCE :** S0-09 à S0-12 qualifiés ensuite. Échec = rapport FAIL et blocage, pas affirmation de succès.

**État par gate au 2 janvier 2027 :**

| Gate | État | Preuve principale |
|---|---|---|
| S0-01 | PASS | SHA-256 ISO + signature PGP Fedora 45 vérifiée |
| S0-02 | PASS | Boot UEFI OVMF/QEMU, GRUB 2.12, `fw_platform_size=64` |
| S0-03 | PASS | Kickstart OEMDRV, installation OSTree, redémarrage sur `vda` |
| S0-04 | PASS | `Desktop=KDE`, `Type=wayland`, `kwin_wayland` 6.8.1, `plasmashell`, capture Plasma |
| S0-05 | PARTIEL | Réseau DHCP/HTTP et btrfs vérifiés ; audio/AZERTY/HiDPI non testés |
| S0-06 | PASS avec réserve | `45.1.4` → `45.20270102.0` (`e59da33e…`, noyau 7.3.11, GPG valide), session Wayland ; réserve : disque agrandi et ligne racine fstab retirée pour composefs |
| S0-07 | PASS | `rpm-ostree rollback` → `45.1.4` (`e1cf7c36…`, noyau 7.2.11), session Wayland, données intactes |
| S0-08 | PASS | `/home/archios/s0-home.txt`, préfixe WCE `7z.exe`, archive et extraction SHA-256 inchangés après upgrade, rollback et retour |
| S0-09 | OUVERT | `/dev/ntsync` absent ; pas de GPU/Vulkan (VGA QEMU, TCG) |
| S0-10 | OUVERT | Aucun test négatif de confinement |
| S0-11 | PASS | Wine 11 x64 importé/vérifié, `wce doctor` `ok:true`, `7z.exe` exécuté |
| S0-12 | PASS (CLI + menu) | 7-Zip installé, archive/extraction/test, SHA-256 identique ; fenêtre `7zFM.exe` vérifiée visuellement sous XWayland ; lancement depuis le menu Plasma validé avec une entrée `.desktop` de laboratoire |

Détails VM : [S0-02-uefi-vm-kinoite.md](S0-02-uefi-vm-kinoite.md),
[S0-06-07-08-update-rollback.md](S0-06-07-08-update-rollback.md) et
[S0-user-account-plasma-7zip.md](S0-user-account-plasma-7zip.md). Préqualification conteneur
Fedora 45 (17 dépendances système résolues en `/lib64`, même scénario WCE/7-Zip) :
[S0-fedora45-runtime-container.md](S0-fedora45-runtime-container.md).

## Prévention des dommages

- Utiliser uniquement une VM et un disque virtuel de test ; ne jamais installer sur un disque de l'hôte.
- Vérifier snapshots et sauvegardes avant tests destructifs ; ne pas supposer qu'un rollback système restaure `/home` ou le firmware.
- Ne désactiver ni Secure Boot ni protections LSM pour forcer un test ; déclarer le profil non qualifié et rechercher la cause.
- Ne pas mélanger un Wine compilé pour Debian avec les bibliothèques système Fedora sans réévaluation de l'ABI et des dépendances.
- Ne pas installer le runtime WCE dans `/usr` sans contrat d'upgrade/réversibilité ; préférer store de runtimes versionnés.

## W1.1 — prérequis déjà fusionné

W1.1 (manifeste v2, runtime Wine 11.0 réel et qualification 7-Zip 26.02) a été poussé, validé par la CI
Linux/Windows et **fusionné sur `main` via la PR #3** (commit `3eeff21`). La
[preuve W1.1](../wce/W1.1-WINE-11.0.md) reste circonscrite à un conteneur Debian trixie/Xvfb et ne
qualifie **pas** Fedora : les 17 dépendances système déclarées dans le manifeste doivent être
vérifiées sous Fedora 45 (présence, ABI, chargement effectif), ce qui relève des gates S0-09,
S0-11 et S0-12.

## Livrable suivant

Après qualification S0, produire un script de construction de l'image S1, un manifeste de dépendances figées, une vérification SHA-256 et un protocole de démarrage/rollback en VM. Une documentation seule ne constitue pas une image ArchiOS.
