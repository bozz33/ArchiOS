# WCE Controller — tranches W1 et W1.2

Contrôleur en ligne de commande du moteur de compatibilité Windows d'ArchiOS, écrit en Rust
sans dépendance externe. Cette tranche W1 fournit le socle vérifiable de gestion des runtimes,
des profils d'applications et des préfixes isolés ; W1.2 ajoute le verrouillage multi-instance,
la protection des préfixes en cours d'utilisation et la récupération après incident ; W1.1-B
étend le manifeste aux modes, liens symboliques internes et dépendances système déclarées, avec
un générateur `wce runtime manifest`. **Elle n'est pas encore intégrée à une image S1 et aucun
binaire de runtime tiers n'est versionné dans le dépôt** : la CI utilise un faux exécutable Wine
pour vérifier le contrat de lancement ; les essais avec Wine 11.0 réel sont décrits dans la
[preuve W1.1](../../docs/wce/W1.1-WINE-11.0.md).

## Périmètre livré

| Commande | Rôle |
|---|---|
| `wce init` | Crée `config.json`, `runtimes/`, `prefixes/`, `apps/`, `logs/` et `locks/` ; idempotent. |
| `wce runtime import <manifeste>` | Importe localement un runtime après contrôle du manifeste, des chemins et des empreintes SHA-256 ; copie atomique vers le magasin. |
| `wce runtime verify <id>` | Recalcule toutes les empreintes, contrôle tailles, modes et cibles de liens ; détecte entrée manquante, altérée ou inattendue. |
| `wce runtime manifest <répertoire> ...` | Génère un manifeste de schéma 2 depuis une arborescence locale (fichiers, modes, liens internes, dépendances système déclarées, empreinte de source). |
| `wce runtime select <type> <id>` | Sélectionne la version active de `wine`, `dxvk` ou `vkd3d-proton`. Un runtime `experimental` exige `--allow-experimental`. |
| `wce runtime list` | Inventaire des runtimes installés et sélection active. |
| `wce runtime remove <id> [--force]` | Supprime un runtime ; refuse s'il est sélectionné sans `--force`. |
| `wce doctor [--json]` | Contrôle architecture, base Linux, session Wayland, noyau, NTSYNC, état du magasin et intégrité des runtimes sélectionnés. |
| `wce install <installateur.exe> [-- <arguments>]` | Vérifie qu'il s'agit d'un PE x64, enregistre le profil, crée un préfixe isolé et lance l'installateur avec `WINEPREFIX` et `WINEARCH=win64` ; les arguments après `--` sont transmis à l'installateur (ex. `/S`). |
| `wce run <application> [--exe <chemin>] [-- <arguments>]` | Lance l'exécutable enregistré dans le préfixe de l'application et propage son code de sortie. |
| `wce list` | Liste les profils et leur état (`installing`, `installed`, `failed`). |
| `wce remove <application> [--purge]` | Retire le profil en conservant le préfixe par défaut ; `--purge` efface aussi le préfixe. Refusé si l'application est utilisée par une autre opération. |
| `wce recover [--json]` | Nettoie les répertoires de staging abandonnés, marque en échec les installations interrompues (hors opérations actives), signale préfixes manquants, invalides ou orphelins sans rien supprimer d'inconnu. |

Options globales : `--data-dir <répertoire>` ou la variable `WCE_DATA_DIR` (par défaut
`$XDG_DATA_HOME/archios/wce`, sinon `~/.local/share/archios/wce` sous Linux,
`%LOCALAPPDATA%\ArchiOS\WCE` sous Windows).

## Modèle de manifeste de runtime

Le manifeste est un JSON strict. Le schéma 2 est émis par le contrôleur ; les manifestes de
schéma 1 restent acceptés. Champs inconnus refusés :

```json
{
  "schema_version": 2,
  "runtimes": [
    {
      "id": "wine-11.0-exemple",
      "kind": "wine",
      "version": "11.0",
      "license": "LGPL-2.1-or-later",
      "source": "https://dl.winehq.org/wine/source/11.0/wine-11.0.tar.xz",
      "source_sha256": "<64 caractères hexadécimaux>",
      "architecture": "x86_64",
      "qualification": "experimental",
      "entrypoint": "bin/wine",
      "system_dependencies": ["libc.so.6", "libX11.so.6"],
      "files": [
        { "path": "bin/wine", "type": "file", "sha256": "<64 hex>", "size": 123, "mode": "0755" },
        { "path": "bin/wine64", "type": "symlink", "target": "wine" }
      ]
    }
  ]
}
```

Règles de validation :

- `kind` : `wine`, `dxvk` ou `vkd3d-proton` ; `qualification` : `qualified` ou `experimental`.
- `id` : minuscules ASCII, une seule composante de chemin, sans `..`, sans nom réservé Windows.
- `source` : URL `https://` non vide ; `license` : non vide. `source_sha256` et `architecture`
  sont facultatifs. Ces champs documentent la provenance mais **ne remplacent pas** une chaîne de
  confiance signée (TUF/signatures) prévue ultérieurement.
- `files` : chemins relatifs uniquement, sans `..`, chemin absolu, `\`, `:`, segment vide ou
  caractère de contrôle.
  - `type: "file"` (défaut au schéma 1) : `sha256` obligatoire, `size` et `mode` octaux facultatifs.
    Le mode est réappliqué et vérifié sous Unix.
  - `type: "symlink"` : `target` relatif obligatoire, `sha256`/`size`/`mode` interdits ; la cible
    normalisée doit rester dans l'arborescence du runtime et exister ; les chaînes de liens qui
    sortent du runtime sont refusées. L'import de liens symboliques n'est pris en charge que sous
    Unix (refus explicite sous Windows).
- `system_dependencies` : noms de bibliothèques/packages de l'hôte **non copiés** dans le runtime
  (séparation runtime Wine / bibliothèques natives Fedora). Ils sont déclarés et conservés dans
  l'enregistrement ; leur résolution par `wce doctor` reste à implémenter.
- Un runtime `wine` doit déclarer un `entrypoint` présent dans `files` et de type `file`.
- L'installation est refusée si l'identifiant existe déjà ou si une empreinte diverge. Les fichiers
  sont copiés dans un répertoire de staging, re-hachés après copie, synchronisés puis renommés
  atomiquement dans `runtimes/<id>/`.
- Import **strictement local** : aucun téléchargement, aucune acquisition de DLL inconnue.
  `wce runtime manifest <répertoire>` produit le manifeste sans téléchargement ni copie.

Arborescence du répertoire de données :

```text
<data-dir>/
  config.json                    # runtimes sélectionnés par type
  apps/<id>.json                 # profil d'application (installateur, SHA-256, état, runtime)
  prefixes/<id>/                 # préfixe Wine isolé de l'application
  runtimes/<id>/runtime.json     # spécification complète + date d'installation
  runtimes/<id>/tree/...         # fichiers vérifiés du runtime
  locks/*.lock                   # verrous consultatifs OS (état, application, runtime)
  logs/wce.jsonl                 # événements structurés (une ligne JSON par événement)
```

## Verrouillage, protection des préfixes et récupération (W1.2)

Verrous consultatifs de fichiers (`flock` sous Unix, `LockFileEx` sous Windows), non bloquants
et libérés automatiquement par le système à la fermeture du descripteur ou à la mort du
processus : aucun verrou orphelin après un crash.

| Opération | Verrou état | Verrou application | Verrou runtime |
|---|---|---|---|
| `runtime import` | partagé | — | exclusif (durant la copie) |
| `runtime select` | exclusif | — | partagé |
| `runtime remove` | exclusif | — | exclusif |
| `install` | — | exclusif (validation + installateur) | partagé (validation + installateur) |
| `run` | — | partagé (durée du processus) | partagé (durée du processus) |
| `remove` (avec ou sans `--purge`) | — | exclusif | — |
| `recover` | exclusif | test exclusif non bloquant par application | — |
| `init` | exclusif | — | — |

Conséquences vérifiées par les tests réels (deux processus `wce`) :

- plusieurs `wce run` de la même application peuvent s'exécuter simultanément (verrou partagé) ;
- `wce remove` et `wce remove --purge` échouent tant qu'une exécution ou une installation de
  l'application est active, et le préfixe n'est pas modifié ;
- `wce runtime remove --force` échoue tant qu'une application utilise le runtime ;
- `wce recover` détecte l'application active via le verrou et l'ignore ; après arrêt, il peut
  nettoyer un staging abandonné et marquer en `failed` une installation laissée en `installing` ;
- les préfixes orphelins, les profils sans préfixe ou les préfixes non répertoire sont signalés
  par `wce recover` et `wce doctor` (`apps.profiles`), sans suppression automatique de contenu
  inconnu.

Limites du verrouillage : ces verrous protègent les invocations WCE entre elles sur un magasin
local (système de fichiers local) ; ils ne constituent pas un sandbox contre un processus hostile
du même utilisateur ni une isolation réseau. Un processus Wine lancé hors WCE n'est pas détecté.
Les commandes échouent immédiatement si un verrou incompatible est détenu (pas d'option d'attente).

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
wce recover
wce remove 7zip --purge
```

`wce` est le binaire produit par `cargo build` (`target/debug/wce` ou `target/release/wce`).

## Garanties et contrôles

- **Intégrité** : SHA-256, tailles, modes Unix et cibles de liens vérifiés à l'import, par
  `runtime verify` et par `wce doctor` ; contrôle rapide de l'empreinte de l'entrypoint avant
  chaque lancement. Un runtime altéré est refusé. Les liens symboliques sont confinés à
  l'arborescence du runtime.
- **Séparation** : chaque application possède son préfixe `prefixes/<id>` ; les identifiants et
  chemins de manifeste sont validés contre traversée, liens symboliques et noms réservés. Le
  répertoire `prefixes/` et le préfixe sont contrôlés avant usage, purge et lancement.
- **Concurrence** : verrous consultatifs par état, application et runtime ; une suppression ne
  peut pas effacer un préfixe ou un runtime pendant son utilisation par WCE.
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
- **Pas de runtime binaire versionné dans le dépôt** : Wine/WoW64/DXVK/VKD3D-Proton ne sont pas
  commités ; la campagne W1.1 porte sur Wine 11.0 réel dans un environnement de laboratoire et ne
  constitue pas une qualification générale de compatibilité Windows.
- **Dépendances système déclaratives** : `system_dependencies` n'est pas encore résolu/vérifié
  automatiquement par `doctor` ; l'absence d'une bibliothèque hôte provoque l'échec du chargement
  par le système, pas une pré-vérification WCE.
- **Formats** : MSI, PE32/WoW64, `.NET`, COM/OLE, WebView2 non pris en charge à ce stade (W3).
- **Pas de GUI, D-Bus, intégration Plasma, associations `.exe` ni raccourcis** (W2).
- **Récupération bornée** : `recover` nettoie les staging et marque les installations interrompues ;
  il ne reconstruit pas un préfixe ni ne répare un état applicatif interne à Wine.
- **Journal non inviolable** : JSONL local, sans signature ni ancrage externe.
- **Provenance** : le manifeste fixe source et licence, mais aucune signature de manifeste ni
  politique TUF/révocation n'est encore implémentée.

## Tests

```sh
cargo test --locked --manifest-path wce/controller/Cargo.toml
cargo fmt --check --manifest-path wce/controller/Cargo.toml
```

- 34 tests unitaires : SHA-256 (vecteurs FIPS), JSON strict (échappements, surrogates, rejets),
  identifiants, manifeste v1/v2 (liens, modes, dépendances, rejets), générateur de manifeste,
  configuration/enregistrements, détection PE et verrous partagés/exclusifs.
- 16 tests d'intégration via le binaire `wce` : idempotence de `init`, import/verify/sélection,
  détection d'altération par `verify` et `doctor`, refus de traversée et de mauvais digest sans
  staging résiduel, génération `runtime manifest` puis import/verify (mode et lien symbolique
  contrôlés), arguments d'installateur transmis, indisponibilité runtime, validation PE avant
  enregistrement, parcours install/run/list/remove, échec d'installateur enregistré, drapeau
  expérimental, refus d'un entrypoint altéré, suppression `--purge`, récupération `recover`
  (staging, installation interrompue, préfixe manquant/orphelin conservé) et concurrence réelle
  (deux `wce run` simultanés, `remove --purge` et `runtime remove` bloqués pendant l'exécution,
  `recover` qui ignore l'application active).
- Les scénarios qui exécutent un faux Wine sont activés sous Unix ; la compilation et les tests
  de logique sont prévus pour Linux et Windows dans `.github/workflows/wce.yml`.
- Ces tests valident le contrôleur et ses contrats, **pas** Wine, les applications Windows ni
  l'image ArchiOS.
