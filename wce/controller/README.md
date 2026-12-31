# WCE Controller — première tranche W1

Contrôleur en ligne de commande du moteur de compatibilité Windows d'ArchiOS, écrit en Rust
sans dépendance externe. Cette tranche W1 fournit le socle vérifiable de gestion des runtimes,
des profils d'applications et des préfixes isolés. **Elle n'est pas encore intégrée à une image
S1 et ne contient aucun runtime Wine réel** : les essais automatisés utilisent un faux
exécutable Wine pour vérifier le contrat de lancement, pas le comportement de Wine.

## Périmètre livré

| Commande | Rôle |
|---|---|
| `wce init` | Crée `config.json`, `runtimes/`, `prefixes/`, `apps/` et `logs/` ; idempotent. |
| `wce runtime import <manifeste>` | Importe localement un runtime après contrôle du manifeste, des chemins et des empreintes SHA-256 ; copie atomique vers le magasin. |
| `wce runtime verify <id>` | Recalcule toutes les empreintes et détecte fichier manquant, altéré ou inattendu. |
| `wce runtime select <type> <id>` | Sélectionne la version active de `wine`, `dxvk` ou `vkd3d-proton`. Un runtime `experimental` exige `--allow-experimental`. |
| `wce runtime list` | Inventaire des runtimes installés et sélection active. |
| `wce runtime remove <id> [--force]` | Supprime un runtime ; refuse s'il est sélectionné sans `--force`. |
| `wce doctor [--json]` | Contrôle architecture, base Linux, session Wayland, noyau, NTSYNC, état du magasin et intégrité des runtimes sélectionnés. |
| `wce install <installateur.exe>` | Vérifie qu'il s'agit d'un PE x64, enregistre le profil, crée un préfixe isolé et lance l'installateur avec `WINEPREFIX` et `WINEARCH=win64`. |
| `wce run <application> [--exe <chemin>] [-- <arguments>]` | Lance l'exécutable enregistré dans le préfixe de l'application et propage son code de sortie. |
| `wce list` | Liste les profils et leur état (`installing`, `installed`, `failed`). |
| `wce remove <application> [--purge]` | Retire le profil en conservant le préfixe par défaut ; `--purge` efface aussi le préfixe. |

Options globales : `--data-dir <répertoire>` ou la variable `WCE_DATA_DIR` (par défaut
`$XDG_DATA_HOME/archios/wce`, sinon `~/.local/share/archios/wce` sous Linux,
`%LOCALAPPDATA%\ArchiOS\WCE` sous Windows).

## Modèle de manifeste de runtime

Le manifeste est un JSON strict (`schema_version` 1, champs inconnus refusés) :

```json
{
  "schema_version": 1,
  "runtimes": [
    {
      "id": "wine-11.0-exemple",
      "kind": "wine",
      "version": "11.0",
      "license": "LGPL-2.1-or-later",
      "source": "https://exemple.invalid/wine-11.0",
      "qualification": "qualified",
      "entrypoint": "bin/wine",
      "files": [
        { "path": "bin/wine", "sha256": "<64 caractères hexadécimaux>", "size": 123 }
      ]
    }
  ]
}
```

Règles de validation :

- `kind` : `wine`, `dxvk` ou `vkd3d-proton` ; `qualification` : `qualified` ou `experimental`.
- `id` : minuscules ASCII, une seule composante de chemin, sans `..`, sans nom réservé Windows.
- `source` : URL `https://` non vide ; `license` : non vide. Ces champs documentent la provenance
  mais **ne remplacent pas** une chaîne de confiance signée (TUF/signatures) prévue ultérieurement.
- `files` : chemins relatifs uniquement, sans `..`, chemin absolu, `\`, `:`, segment vide ou
  caractère de contrôle ; chaque fichier porte une empreinte SHA-256 (et une taille facultative).
- Un runtime `wine` doit déclarer un `entrypoint` présent dans `files`.
- L'installation est refusée si l'identifiant existe déjà ou si une empreinte diverge. Les fichiers
  sont copiés dans un répertoire de staging, re-hachés après copie, synchronisés puis renommés
  atomiquement dans `runtimes/<id>/`.
- Import **strictement local** : aucun téléchargement, aucune acquisition de DLL inconnue.

Arborescence du répertoire de données :

```text
<data-dir>/
  config.json                    # runtimes sélectionnés par type
  apps/<id>.json                 # profil d'application (installateur, SHA-256, état, runtime)
  prefixes/<id>/                 # préfixe Wine isolé de l'application
  runtimes/<id>/runtime.json     # spécification complète + date d'installation
  runtimes/<id>/tree/...         # fichiers vérifiés du runtime
  logs/wce.jsonl                 # événements structurés (une ligne JSON par événement)
```

## Exemple d'utilisation

```sh
cargo build --release --locked --manifest-path wce/controller/Cargo.toml
wce init
wce runtime import ./manifest-wine.json --id wine-11.0-exemple
wce runtime select wine wine-11.0-exemple
wce doctor
wce install ./7z2602-x64.exe --id 7zip --name "7-Zip" \
  --executable 'C:\Program Files\7-Zip\7zFM.exe'
wce run 7zip -- --help
wce list
wce remove 7zip --purge
```

`wce` est le binaire produit par `cargo build` (`target/debug/wce` ou `target/release/wce`).

## Garanties et contrôles

- **Intégrité** : SHA-256 vérifié à l'import, par `runtime verify` et par `wce doctor` ; contrôle
  rapide de l'empreinte de l'entrypoint avant chaque lancement. Un runtime altéré est refusé.
- **Séparation** : chaque application possède son préfixe `prefixes/<id>` ; les identifiants et
  chemins de manifeste sont validés contre traversée, liens symboliques et noms réservés.
- **Exécution** : seuls les PE x64 (machine AMD64) sont acceptés à ce stade ; MSI, PE32/x86 et
  ARM64 sont refusés avec un message explicite. Les runtimes `experimental` exigent un drapeau
  explicite pour être sélectionnés, installés ou lancés.
- **État** : écritures atomiques (temporaire + `fsync` + `rename`), journal JSONL horodaté.
- **Suppression** : `remove` conserve le préfixe par défaut ; `--purge` vérifie que la cible est
  un répertoire ordinaire sous `prefixes/` avant suppression.
- **Aucune automatisation réseau** : le contrôleur ne télécharge rien et ne contourne aucun
  mécanisme de protection.

## Limites connues (W1)

- **Pas d'isolation noyau ni de restriction d'accès aux documents** : Wine expose encore le
  système de fichiers hôte via ses lecteurs par défaut ; les préfixes séparés ne constituent pas
  un sandbox. Les ACL/portails/sandbox appartiennent aux jalons suivants.
- **Pas de runtime réel empaqueté** : Wine/WoW64/DXVK/VKD3D-Proton ne sont pas construits ni
  importés dans ce dépôt ; aucun résultat de compatibilité réelle n'est revendiqué.
- **Formats** : MSI, PE32/WoW64, `.NET`, COM/OLE, WebView2 non pris en charge à ce stade (W3).
- **Pas de GUI, D-Bus, intégration Plasma, associations `.exe` ni raccourcis** (W2).
- **Pas de verrouillage multi-instance** : deux invocations concurrentes ne sont pas coordonnées.
- **Journal non inviolable** : JSONL local, sans signature ni ancrage externe.
- **Provenance** : le manifeste fixe source et licence, mais aucune signature de manifeste ni
  politique TUF/révocation n'est encore implémentée.

## Tests

```sh
cargo test --locked --manifest-path wce/controller/Cargo.toml
cargo fmt --check --manifest-path wce/controller/Cargo.toml
```

- 27 tests unitaires : SHA-256 (vecteurs FIPS), JSON strict (échappements, surrogates, rejets),
  identifiants, manifeste, configuration/enregistrements, détection PE.
- 13 tests d'intégration via le binaire `wce` : idempotence de `init`, import/verify/sélection,
  détection d'altération par `verify` et `doctor`, refus de traversée et de mauvais digest sans
  staging résiduel, indisponibilité runtime, validation PE avant enregistrement, parcours
  install/run/list/remove, échec d'installateur enregistré, drapeau expérimental, refus d'un
  entrypoint altéré et suppression `--purge`.
- Les scénarios qui exécutent un faux Wine sont activés sous Unix ; la compilation et les tests
  de logique sont prévus pour Linux et Windows dans `.github/workflows/wce.yml`.
- Ces tests valident le contrôleur et ses contrats, **pas** Wine, les applications Windows ni
  l'image ArchiOS.
