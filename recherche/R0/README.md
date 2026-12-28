# Windows Compatibility — audit R0 (3 décembre 2026)

**Livraison initiale de recherche**, sans installation de Windows dans l'OS et sans machine virtuelle.
Aucun dépôt tiers ni dépôt de l'utilisateur n'a été modifié.

## Révisions gelées pour reproduire l'audit

- Wine miroir GitHub `wine-mirror/wine` : `7736055841885e460a84012193d799a8fd3be713` (commit 2026-12-02 UTC).
- ReactOS `reactos/reactos` : `539b424a612dca6260fc2b027455063895040c5d` (commit 2026-12-02 UTC).
- Wine 11.0 = référence stable; 11.23 = version de développement du 2026-11-27. L'audit GitHub `master` ci-dessus est une photographie distincte, **pas** l'archive Wine 11.23.
- ReactOS 0.4.16 = version diffusée le 2026-08-29; `master` ci-dessus est une photographie distincte.

## Fichiers

- `docs/R0_rapport.md` : résultats sourcés, matrice de priorités et limites.
- `tools/source_inventory.py` : inventaire local des fichiers ciblés sur clones Git *déjà présents*.
- `probes/win32_probe.c` : tests Win32 minimaux : handles, événements, partage de fichiers.
- `tools/compare_results.py` : comparateur JSONL Windows natif vs Wine.
- `tests/test_compare_results.py` : tests unitaires du comparateur.
- `results/example_*.jsonl` : résultats **synthétiques de démonstration**, jamais des mesures réelles.

## 1. Inventorier les dépôts sur une machine reliée à Internet

```bash
git clone https://github.com/wine-mirror/wine.git wine
git clone https://github.com/reactos/reactos.git reactos
git -C wine checkout --detach 7736055841885e460a84012193d799a8fd3be713
git -C reactos checkout --detach 539b424a612dca6260fc2b027455063895040c5d
python3 tools/source_inventory.py --wine ./wine --reactos ./reactos --out ./results/inventory.csv
```

Lire les licences et la documentation de compilation de chaque projet avant toute redistribution. Les clones sont volumineux; aucune installation de Wine ou ReactOS n'est réalisée automatiquement par ce paquet.

## 2. Compiler **une seule fois** le binaire de test Windows (PE x86-64)

Sur Linux (prérequis MinGW-w64 ; aucune VM) :

```bash
x86_64-w64-mingw32-gcc -Wall -Wextra -O2 probes/win32_probe.c -o probes/win32_probe.exe
sha256sum probes/win32_probe.exe > results/probe_sha256.txt
```

**Copier exactement ce même fichier `win32_probe.exe`** sur le PC Windows physique (USB vérifiée ou transfert sécurisé). Ne pas le recompiler de façon différente : l'identité du binaire est une condition importante de comparaison.

Sur le PC Windows (terminal CMD, dossier contenant le .exe) :

```bat
win32_probe.exe > windows.jsonl
certutil -hashfile win32_probe.exe SHA256
```

Récupérer les deux fichiers `windows.jsonl` et le hash; comparer ce hash à celui de Linux.

## 3. Exécuter la même sonde avec Wine sur Linux

Prérequis : Wine installé depuis les dépôts de la distribution. Revenir sur la machine Linux avec le **même exécutable** PE.

```bash
export WINEPREFIX="$HOME/.local/share/windows-compat-r0"
wineboot -u
wine probes/win32_probe.exe > results/wine.jsonl
python3 tools/compare_results.py --windows results/windows.jsonl --wine results/wine.jsonl --out results/compare.json
```

Ne pas monter ou exécuter une ISO Windows dans notre Linux final : la machine Windows est **uniquement** une référence de laboratoire. Le test peut retourner un code non nul s'il constate une incompatibilité; conserver la sortie JSONL malgré ce code. Avant la publication des résultats, archiver la version exacte de Windows, le résultat de `wine --version`, la version du noyau (`uname -r`), le modèle du CPU et les sommes SHA-256 de l'exécutable.

## 4. Vérifier les outils livrés (testé dans cette livraison)

```bash
python3 -m unittest discover -s tests -v
python3 tools/compare_results.py --windows results/example_windows.jsonl --wine results/example_wine.jsonl --out results/example_diff.json
```

**Attention :** les exemples ne sont pas des tests d'applications exécutés. Le comparateur se contente d'identifier les écarts sur les cas mesurés. Il ne prouve ni l'absence de bugs ni une compatibilité à 100 %.
