# ArchiOS

Projet de recherche et développement d’un système d’exploitation basé sur Linux, avec un moteur de compatibilité applicative Windows.

## Développement de WCE

Le premier outil de [contrôle des transferts de fichiers](wce/tests/dnd/) vérifie le nom et le SHA-256 après un glisser-déposer. Les tests couvrent notamment une annulation suivie du dépôt d’un autre fichier.

Les [prototypes Wine et essais X11 / Wayland](https://github.com/bozz33/ArchiOS/tree/recherche/recherche/R2.3) et les [résultats de reprise après annulation](https://github.com/bozz33/ArchiOS/tree/recherche/recherche/R2.3/H) sont disponibles dans le laboratoire. Les correctifs expérimentaux ne sont pas intégrés à une image système.

La branche `recherche` est dédiée aux études techniques, aux preuves expérimentales et aux plans de qualification. Aucun niveau de compatibilité globale n’est encore certifié.

[Consulter les études et le registre de qualification dans la branche recherche.](https://github.com/bozz33/ArchiOS/blob/recherche/recherche/README.md)

Les VM sont utilisées uniquement dans le laboratoire de qualification. L'objectif de production reste l'exécution d'applications Windows sur Linux sans système Windows invité.

Licence des contributions originales : [Apache-2.0](LICENSE). Voir [NOTICE](NOTICE) pour le périmètre des composants tiers.
