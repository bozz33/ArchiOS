# S0 — Préqualification Fedora 45 en conteneur du runtime Wine 11 et du contrôleur WCE

**Date :** 2026-12-31  
**Statut :** **PASS en conteneur Fedora 45 (espace utilisateur, Xvfb/X11)** pour S0-11 et S0-12 partiels.  
**Hors périmètre :** image Kinoite/Plasma, KWin/Wayland, VM UEFI, installation disque, rpm-ostree, matériel physique, GPU.

## 1. Objet

Vérifier que le runtime Wine 11.0 construit sous Debian trixie et le contrôleur WCE
fonctionnent avec les **bibliothèques système de Fedora 45**, sans supposer la portabilité du
binaire Debian, et que 7-Zip 26.02 peut être installé, exercé et retiré via WCE dans cet
environnement Fedora.

## 2. Environnement

- Conteneur Docker `fedora:45` : `Fedora Linux 45 (Container Image)`, `x86_64`.
- Noyau de l'hôte : `6.6.114.1-microsoft-standard-WSL2`.
- Contrôleur : binaire Linux `wce` compilé depuis `main` (`3eeff21`), SHA-256
  `1b5dc8286e75826a9e7ce8ddf0bb46e62d9d646373ca80ac3348aa98d397d5cf`.
- Affichage : Xvfb Fedora (`xorg-x11-server-Xvfb-21.1.26-1.fc45.x86_64`).
- Paquets installés pour satisfaire les 17 dépendances système déclarées, Xvfb et l'outillage
  de qualification : `glibc-2.44-2.fc45`, `libX11-1.8.13-3.fc45`, `libXext-1.3.6-6.fc45`,
  `libXcomposite-0.4.6-8.fc45`, `libXcursor-1.2.3-5.fc45`, `libXfixes-6.0.1-8.fc45`,
  `libXi-1.8.4-1.fc45`, `libXinerama-1.1.5-11.fc45`, `libXrandr-1.5.4-8.fc45`,
  `libXrender-0.9.12-5.fc45`, `fontconfig-2.18.4-1.fc45`, `freetype-2.14.3-3.fc45`,
  `gnutls-3.8.13-3.fc45`, `krb5-libs-1.22.2-11.fc45`, `libunwind-1.8.3-4.fc45`,
  `xorg-x11-server-Xvfb-21.1.26-1.fc45`, `diffutils-3.12-6.fc45` (requis par le script de
  comparaison de fichiers, pas par Wine).

## 3. Dépendances système déclarées

Les 17 entrées `system_dependencies` du manifeste
[`wine-11.0-runtime.json`](../../wce/runtime-build/wine-11.0/manifest-wine-11.0-x86_64.json)
ont été résolues par `ldconfig -p` sous Fedora 45, toutes en `/lib64` (x86-64) :

`libX11.so.6`, `libXcomposite.so.1`, `libXcursor.so.1`, `libXext.so.6`, `libXfixes.so.3`,
`libXi.so.6`, `libXinerama.so.1`, `libXrandr.so.2`, `libXrender.so.1`, `libc.so.6`,
`libfontconfig.so.1`, `libfreetype.so.6`, `libgnutls.so.30`, `libgssapi_krb5.so.2`,
`libkrb5.so.3`, `libm.so.6`, `libunwind.so.8`.

Le chargement effectif est atteste par l'exécution réelle de Wine et de 7-Zip ci-dessous.
`wce doctor` ne résout toujours pas automatiquement cette liste ; la vérification est
aujourd'hui manuelle/`ldconfig`.

## 4. Résultats du parcours WCE

Journal complet : [`docs/wce/evidence/W1.1-fedora45-qualification.log`](../wce/evidence/W1.1-fedora45-qualification.log)
(SHA-256 `0579623fd31eff12e6323fa39333336451e65fee4f13000363d35acbade1ea1d`).

| Étape | Résultat Fedora 45 |
|---|---|
| `wce init` | PASS |
| `wce runtime import` | PASS — 1 430 fichiers, 12 liens symboliques, 888 302 480 octets, `verified: true` |
| `wce runtime verify` | PASS — `ok: true` |
| `wce runtime select wine wine-11.0-x86_64 --allow-experimental` | PASS |
| `wce doctor --json` | PASS — `ok: true`, 4 PASS, 6 WARN, 0 FAIL ; `host.os` = « Fedora sans variante Kinoite détectée » (conteneur `fedora:45`, pas image Kinoite) |
| `wce install 7z2602-x64.exe ... -- /S` | PASS — SHA-256 installateur `6745fa76…2ef0`, préfixe `prefixes/7zip` |
| Création archive 7z | PASS — 159 octets |
| Extraction et comparaison | PASS — SHA-256 référence = extrait `fa0337072dd546331880da1c973191663ec8114e3eb5f7a9bfe2423563f6a152` |
| Test archive (`7z t`) | PASS — `Everything is Ok` (7-Zip 26.02 x64) |
| `remove`, réinstallation `--reuse-prefix`, `7z t` | PASS |
| `remove --purge`, `recover` | PASS — aucune anomalie |

Le même avertissement que sous Debian apparaît : `failed to start syswow64\rundll32.exe`
(runtime construit `x86_64` uniquement, sans PE32/WoW64). Les invites Mono/Gecko sont
neutralisées par `WINEDLLOVERRIDES=mscoree,mshtml=`.

## 5. Ce que cette preuve établit — et ce qu'elle n'établit pas

**Établi :** le runtime Wine 11 compilé sous Debian trixie et le contrôleur WCE (binaire
Debian bookworm) s'exécutent avec la glibc 2.44 et les bibliothèques Fedora 45 listées ;
7-Zip 26.02 x64 y fonctionne par `wce install`/`wce run` avec Xvfb.

**Non établi :**

- aucune image **Kinoite** avec KDE Plasma/KWin/Wayland n'a été démarrée ; le conteneur
  `fedora:45` n'est pas l'édition Kinoite et ne fournit ni session Wayland ni compositeur ;
- aucun **boot UEFI**, aucune installation sur disque virtuel ni test rpm-ostree/rollback (S0-02
  à S0-08 restent ouverts) ;
- pas de GPU/Vulkan/audio/NTSYNC ; `WINEDLLOVERRIDES` désactive Mono/Gecko ;
- ce n'est pas une qualification de compatibilité Windows générale ni de Fedora Kinoite comme
  base définitive (openKylin/Ubuntu restent dans la matrice S0).

## 6. Suite

1. Télécharger et vérifier l'ISO Kinoite 45 (CHECKSUM signé) puis qualifier S0-01/S0-02 en VM UEFI.
2. Rejouer ce scénario dans KDE Plasma/KWin/Wayland et depuis le menu Plasma (S0-12).
3. Ajouter la résolution des `system_dependencies` dans `wce doctor` et construire S1.
