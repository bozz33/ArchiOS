# ArchiOS

Projet de recherche et développement d’un système d’exploitation basé sur Linux, avec un moteur de compatibilité applicative Windows.

## Architecture de référence (S0/S1)

La première version cible **x86-64 (Intel/AMD)**, avec **Fedora Kinoite 45** comme base provisoire, **KDE Plasma 6 / KWin Wayland** pour le bureau, et **WCE (Wine + DXVK + VKD3D-Proton)** pour les applications Windows. Le contrôleur WCE sera développé progressivement en Rust ; l'interface ArchiOS Desktop utilisera Qt/QML et les possibilités de personnalisation Plasma. **ARM64 est un objectif ultérieur non qualifié.**

[Lire la décision d'architecture ADR-0001](docs/architecture/ADR-0001-architecture-systeme.md). Aucune ISO ArchiOS démarrable n'a encore été validée. La base **Fedora Kinoite 45** a été qualifiée en VM UEFI (boot, installation, Plasma/KWin Wayland, WCE + Wine 11 + 7-Zip, mise à jour `rpm-ostree`, rollback, persistance, compte normal Plasma et lancement de 7-Zip depuis le menu) : [rapport S0 VM](docs/architecture/S0-02-uefi-vm-kinoite.md), [update/rollback](docs/architecture/S0-06-07-08-update-rollback.md), [compte/7-Zip](docs/architecture/S0-user-account-plasma-7zip.md).

## Développement de WCE

Le [contrôleur WCE](wce/controller/) (Rust, sans dépendance externe) constitue les tranches W1, W1.2 et W1.1-B : initialisation du magasin, manifeste de runtimes versionnés et digestés (schéma 2 : modes, liens symboliques internes, dépendances système déclarées), générateur `wce runtime manifest`, import local vérifié, sélection de versions, diagnostic `wce doctor`, profils d’applications, préfixes isolés, commandes `install`, `run`, `list`, `remove` et `recover`, verrouillage multi-instance et protection des préfixes en cours d’utilisation. La [preuve W1.1](docs/wce/W1.1-WINE-11.0.md) a importé et vérifié un runtime **Wine 11.0 réel** (1 430 fichiers, 12 liens symboliques), puis installé et exercé 7-Zip 26.02 x64 en laboratoire conteneurisé (Debian trixie/Xvfb). Le runtime binaire n’est pas versionné, la CI du contrôleur utilise toujours un faux Wine, et aucune image S1 n’est encore produite.

Le premier outil de [contrôle des transferts de fichiers](wce/tests/dnd/) vérifie le nom et le SHA-256 après un glisser-déposer. Les tests couvrent notamment une annulation suivie du dépôt d’un autre fichier.

Les [prototypes Wine et essais X11 / Wayland](https://github.com/bozz33/ArchiOS/tree/recherche/recherche/R2.3) et les [résultats de reprise après annulation](https://github.com/bozz33/ArchiOS/tree/recherche/recherche/R2.3/H) sont disponibles dans le laboratoire. Les correctifs expérimentaux ne sont pas intégrés à une image système.

La branche `recherche` est dédiée aux études techniques, aux preuves expérimentales et aux plans de qualification. Aucun niveau de compatibilité globale n’est encore certifié.

[Consulter les études et le registre de qualification dans la branche recherche.](https://github.com/bozz33/ArchiOS/blob/recherche/recherche/README.md)

Les VM sont utilisées uniquement dans le laboratoire de qualification. L'objectif de production reste l'exécution d'applications Windows sur Linux sans système Windows invité.

Licence des contributions originales : [Apache-2.0](LICENSE). Voir [NOTICE](NOTICE) pour le périmètre des composants tiers.
