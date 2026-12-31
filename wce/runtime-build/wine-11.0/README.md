# Runtime Wine 11.0 x86-64 — construction et preuve W1.1

Ces scripts reproduisent l'arbre runtime utilisé pour la preuve de laboratoire
[`docs/wce/W1.1-WINE-11.0.md`](../../../docs/wce/W1.1-WINE-11.0.md).
Les binaires produits (Wine, 7-Zip) ne sont pas versionnés dans le dépôt.

## Fichiers

| Fichier | Rôle |
|---|---|
| `Dockerfile` | Image Debian trixie avec chaîne de build Wine (gcc, mingw-w64 x86-64, Xvfb). |
| `build-runtime.sh` | Vérifie le SHA-256 de l'archive source, configure, compile, installe et ne conserve que l'arbre runtime (`bin/wine`, `wineserver`, liens, `lib/wine`, `share/wine`). |
| `provision-runtime.sh` | Génère le manifeste WCE schéma 2 avec `wce runtime manifest` ; collecte les dépendances ELF et les bibliothèques dlopen déclarées, sans copier de bibliothèque système. |
| `qualify-wine-11.sh` | Parcours WCE complet : import/verify/select/doctor, installation silencieuse 7-Zip 26.02, création/extraction/test d'archive avec vérification SHA-256, `remove`, réinstallation `--reuse-prefix`, `--purge`, `recover`. |
| `manifest-wine-11.0-x86_64.json` | Manifeste généré pour l'arbre runtime de la campagne (1 442 entrées). |

## Enchaînement (conteneur de laboratoire)

```sh
docker build -t archios-wine11-build wce/runtime-build/wine-11.0
docker run -d --name wine11-runtime-build \
  -v "$PWD/artifacts:/artifacts:ro" \
  -v "$PWD/artifacts/wine11-build:/build" \
  archios-wine11-build sleep infinity

# Source officielle vérifiée
curl -fsSL -o artifacts/wine-11.0/wine-11.0.tar.xz \
  https://dl.winehq.org/wine/source/11.0/wine-11.0.tar.xz

# Construction (longue) et génération du manifeste
docker exec wine11-runtime-build sh /build/build-runtime.sh /artifacts/wine-11.0/wine-11.0.tar.xz
docker cp wce/runtime-build/wine-11.0/provision-runtime.sh wine11-runtime-build:/build/
docker exec wine11-runtime-build sh /build/provision-runtime.sh \
  /build/runtime /build/wine-11.0-runtime.json /build/wce wine-11.0-x86_64

# Qualification 7-Zip (installeur 7z2602-x64.exe dans /artifacts/7zip/)
docker cp wce/runtime-build/wine-11.0/qualify-wine-11.sh wine11-runtime-build:/build/
docker exec wine11-runtime-build sh -c 'sh /build/qualify-wine-11.sh'
```

`build-runtime.sh` attend dans `/build` : l'archive source, le binaire Linux `wce` compilé
(`cargo build --release`) et un répertoire `/artifacts/7zip/7z2602-x64.exe` pour la qualification.

## Valeurs de référence

- Wine 11.0 : SHA-256 `c07a6857933c1fc60dff5448d79f39c92481c1e9db5aa628db9d0358446e0701`
- 7-Zip 26.02 x64 : SHA-256 `6745fa76dc2ea031596d8678f6f6b99c3c1b435b4164a63485adbbc7b8d82ef0`
- Manifeste : SHA-256 `d1c8a578b1383b2feae3e79063f307c482f9947a926562b725d07ad3b62d1c4a`
- Arbre runtime : 1 430 fichiers, 12 liens symboliques, 888 302 480 octets de contenu.
