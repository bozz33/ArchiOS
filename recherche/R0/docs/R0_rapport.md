# R0 — Audit initial de compatibilité Windows sur Linux
**Date** : 3 décembre 2026 (UTC)  
**Objectif** : exécuter des applications Windows sur un Linux dérivé d'openKylin, sans machine virtuelle et sans Windows installé dans le produit final.  
**État** : revue documentaire et inspection ciblée de code **effectuées** ; audit exhaustif et essais d'exécution **non effectués**.

## Résumé exécutif

- L'ISO Windows est un **support de référence** et n'est pas un code source. Pour étudier la compatibilité, il faut un Windows de laboratoire sous licence, un SDK/WDK, des tests comportementaux, et les implémentations Wine/ReactOS.
- Réutiliser Wine et contribuer à Wine est préférable à la création d'un moteur Win32 depuis zéro.
- ReactOS met en œuvre des composants NT en noyau; ces sources éclairent la sémantique NT, mais ne peuvent pas être « ajoutées » directement à Linux.
- Le document ReactOS `media/doc/WINESYNC.txt` prouve une **dépendance de synchronisation par module**, pas une équivalence générale de branches. Exemple inspecté : `sdk/tools/widl` indique Wine 10.0; plusieurs `dll/directx/wine/*` indiquent Wine 10.1-dev, tandis que `dsound` demeure forké à Wine 1.3.29 dans la révision étudiée.
- La prise en charge de drivers `.sys` en noyau et la confiance exigée par certaines protections/DRM ne sont pas résolues par les API Win32.
- Aucun « 100 % Windows » n'est revendiqué. Les seules réussites acceptables seront des tests définis, reproductibles, sur un corpus versionné.

## Révisions immuables de l'audit

| Source | Révision figée (Git SHA-1) | Dernier commit daté | Branche de départ |
|---|---|---|---|
| `wine-mirror/wine` | `7736055841885e460a84012193d799a8fd3be713` | 2026-12-02 22:17:38 UTC | `master` |
| `reactos/reactos` | `539b424a612dca6260fc2b027455063895040c5d` | 2026-12-02 07:22:08 UTC | `master` |

**Important :** la révision `master` de Wine n'est **pas** la release stable Wine 11.0 ni nécessairement le tag 11.23. De même, `master` de ReactOS n'est pas le tag 0.4.16. Nous les avons utilisées pour un inventaire actuel et figé; l'étude comparative de tags stables reste une tâche distincte.

## Résultats précis de la lecture de sources

### F1 — Chargeur Windows de Wine
Fichier vérifié : [`dlls/ntdll/loader.c`](https://github.com/wine-mirror/wine/blob/7736055841885e460a84012193d799a8fd3be713/dlls/ntdll/loader.c). La source inclut le traitement des chemins de recherche de DLL et des architectures de modules (x86, x64, ARM, AArch64), ainsi que la configuration des imports, de l'initialisation des modules et des notifications. **Conclusion** : ne pas écrire un chargeur PE alternatif au départ; sonder les lacunes du chargement de modules, manifestes et dépendances.

### F2 — Objets, handles et processus dans Wine
Fichiers vérifiés : [`server/handle.c`](https://github.com/wine-mirror/wine/blob/7736055841885e460a84012193d799a8fd3be713/server/handle.c), [`server/process.c`](https://github.com/wine-mirror/wine/blob/7736055841885e460a84012193d799a8fd3be713/server/process.c). `server/handle.c` définit une table de handles comportant des pointeurs d'objets et des droits d'accès. `server/process.c` décrit un type d'objet processus et les mappings de droits. **Hypothèse de test prioritaire** : héritage, duplication et droits d'accès entre processus doivent conserver les comportements Windows.

### F3 — NTSYNC et attente Windows sous Linux
Fichier vérifié : [`dlls/ntdll/unix/sync.c`](https://github.com/wine-mirror/wine/blob/7736055841885e460a84012193d799a8fd3be713/dlls/ntdll/unix/sync.c). Le code inclut conditionnellement `<linux/ntsync.h>` (`HAVE_LINUX_NTSYNC_H`), et contient un descripteur de périphérique de synchronisation. La documentation du noyau confirme l'API `/dev/ntsync`. **Action** : tester les sémaphores/événements/mutex avec NTSYNC activé puis désactivé; ne pas en inférer un bénéfice sans mesures.

### F4 — Fichiers et partages
Fichiers vérifiés : [`dlls/kernelbase/file.c`](https://github.com/wine-mirror/wine/blob/7736055841885e460a84012193d799a8fd3be713/dlls/kernelbase/file.c), [`dlls/ntdll/tests/file.c`](https://github.com/wine-mirror/wine/blob/7736055841885e460a84012193d799a8fd3be713/dlls/ntdll/tests/file.c). La suite de tests NT file possède des pointeurs d'appel pour `NtCreateFile` et `NtOpenFile`. **Action** : commencer par la sémantique du partage de fichiers, des erreurs, des renommages et des chemins Windows. Le petit `win32_probe.c` livré ici couvre une fraction minime de ce domaine.

### F5 — Référence noyau NT dans ReactOS
Fichiers vérifiés : [`ntoskrnl/ob/obhandle.c`](https://github.com/reactos/reactos/blob/539b424a612dca6260fc2b027455063895040c5d/ntoskrnl/ob/obhandle.c), [`ntoskrnl/io/iomgr/file.c`](https://github.com/reactos/reactos/blob/539b424a612dca6260fc2b027455063895040c5d/ntoskrnl/io/iomgr/file.c). ReactOS maintient les handles dans des tables de processus noyau et vérifie notamment l'utilisation des handles noyau selon `AccessMode`. Les E/S fichiers dépendent d'un état de sécurité et de privilèges. **Conclusion** : décrire les contrats NT pour tester Wine, sans importer directement le noyau ReactOS.

### F6 — Tests communs et risque de dérive
Fichiers vérifiés : [`media/doc/WINESYNC.txt`](https://github.com/reactos/reactos/blob/539b424a612dca6260fc2b027455063895040c5d/media/doc/WINESYNC.txt), tests [`Wine ntdll/file.c`](https://github.com/wine-mirror/wine/blob/7736055841885e460a84012193d799a8fd3be713/dlls/ntdll/tests/file.c) et [`ReactOS ntdll/file.c`](https://github.com/reactos/reactos/blob/539b424a612dca6260fc2b027455063895040c5d/modules/rostests/winetests/ntdll/file.c). Les deux fichiers de tests contiennent une structure et des noms de fonctions communs. **Ce n'est pas une preuve** que leurs contenus ou couvertures sont strictement identiques : il faudra les comparer par `git diff --no-index` ou un outil de comparaison contrôlé.

### F7 — Test de conformité de synchronisation
Fichiers vérifiés : [`Wine ntdll/tests/sync.c`](https://github.com/wine-mirror/wine/blob/7736055841885e460a84012193d799a8fd3be713/dlls/ntdll/tests/sync.c) et [`Wine ntdll/tests/om.c`](https://github.com/wine-mirror/wine/blob/7736055841885e460a84012193d799a8fd3be713/dlls/ntdll/tests/om.c). Les suites comprennent les appels `NtCreateEvent`, `NtCreateMutant`, `NtCreateSemaphore` et des fonctions de gestion des objets. **Action** : faire fonctionner ces suites existantes avant de créer des dizaines de tests maison.

## Matrice d'expériences R1

| Ordre | Domaine | Sonde initiale | Critère d'acceptation |
|---|---|---|---|
| 1 | Événements | `CreateEventW`, `WaitForSingleObject`, `SetEvent`, `ResetEvent` | Même résultat et comportement sur deux environnements |
| 2 | Handles | `DuplicateHandle`, `CloseHandle` | Même état observable et erreurs |
| 3 | Fichiers | `CreateFileW`, `GetLastError`, `FILE_SHARE_*` | Identité des résultats de scénario |
| 4 | Chemins | Cas, séparateurs, Unicode, chemins longs | Rapport par version Windows et configuration de volume |
| 5 | Registre | Permissions et vue 32/64 bits | Correspondances contrôlées |
| 6 | Synchronisation | Tests Wine NTDLL + NTSYNC | Absence de différence régressive et mesure de latence |
| 7 | Chargement PE | Import, DLL, TLS, exception, manifeste | Résultats observables égaux |
| 8 | Applications métiers | Installation, exécution, fonctions et données | Certification par logiciel/version, pas par simple lancement |

**Méthode :** Windows natif (machine A), Wine sur Linux (machine B), même code de sonde, capture JSONL, comparaison. L'ISO sert au déploiement contrôlé de Windows, jamais à cacher Windows dans Linux.

## Décisions d'architecture R0

1. Base Linux/openKylin; cible initiale x86-64.
2. Wine comme moteur user-mode principal; aucun fork personnalisé tant qu'un défaut de conformité reproductible n'a pas été trouvé.
3. ReactOS uniquement pour l'analyse des sémantiques NT et des tests; aucune fusion des noyaux.
4. NTSYNC comme option conditionnelle à valider et non comme prérequis absolu.
5. Publication d'un statut explicite par application et fonction : **non testé**, **échoue**, **partiel**, **passe le corpus défini**. Un test logiciel commercial nécessite licence/conditions respectées.
6. Travail sur les programmes en mode utilisateur avant les dépendances aux pilotes Windows noyau.

## Environnement et limites observées le 3 décembre 2026

- Lecture distante de sources GitHub : **oui**, sur des chemins et révisions précises.
- Dépôts complets clonés localement : **non** (accès Git réseau non disponible dans cet environnement).
- Windows ISO téléchargée ou analysée : **non**.
- Compiler la sonde Windows ou exécuter Wine : **non** (pas de toolchain MinGW-W64/Wine ici).
- Comparateur Python exécuté et testé : voir `results/tool_validation.txt`.
- Modification de dépôt de l'utilisateur, du VPS ou de l'OS installé : **aucune**.

## Sources publiques principales

- Wine 11.0 (2026-01-13) : https://www.winehq.org/news/2026011301
- Wine 11.23 (2026-11-27) : https://www.winehq.org/news/2026112701
- ReactOS 0.4.16 (2026-08-29) : https://reactos.org/project-news/reactos-0416-released/
- Documentation NTSYNC : https://www.kernel.org/doc/html/latest/userspace-api/ntsync.html
- Documentation Microsoft PE : https://learn.microsoft.com/en-us/windows/win32/debug/pe-format
- Documentation Windows API : https://learn.microsoft.com/en-us/windows/win32/apiindex/windows-api-list
- ReactOS Testman : https://reactos.org/testman/
- Dépôts fixes : https://github.com/wine-mirror/wine/tree/7736055841885e460a84012193d799a8fd3be713 , https://github.com/reactos/reactos/tree/539b424a612dca6260fc2b027455063895040c5d

## Prochain livrable technique attendu (R1)

Une campagne sur deux postes physiques avec au minimum les dix observations de la sonde, la version exacte de Windows, `wine --version`, le noyau Linux et les configurations Wine; comparaison automatisée des JSONL; puis une anomalie priorisée et reproduite dans le plus petit cas possible. **Aucune certification de logiciel commercial avant ce résultat.**
