# Étude technique — compatibilité Windows sans virtualisation
**Date : 3 décembre 2026**  
**Périmètre : Windows 11 x86-64 ; Linux (openKylin envisagé) ; Wine ; ReactOS ; applications Win32/Win64 et logiciels modernes**  
**Statut : étude documentaire et lecture ciblée de sources publiques. Pas d'audit intégral des dépôts, pas de compilation, pas de test d'applications ou d'ISO Windows réalisé.**

## 1. Résultat principal

Une ISO officielle de Windows sert à installer un **système de référence** et à inventorier les binaires et dépendances (WIM/ESD, DLL, pilotes, manifestes). Elle ne contient pas le code source. L'essentiel de la compréhension provient des SDK/WDK, spécifications ouvertes, symboles et outils de débogage autorisés, de programmes de test et de l'examen des implémentations libres.

Pour conserver Linux sans VM, la seule stratégie raisonnable est une couche de compatibilité **de type Wine**, complétée par des implémentations spécifiques et des adaptations Linux ciblées. ReactOS n'est pas un module interchangeable avec le noyau Linux ; c'est un système NT indépendant. **Une compatibilité universelle de 100 % ne peut pas être garantie**, surtout pour les pilotes noyau, les protections à attestation matérielle, les DRM et les composants propriétaires non documentés.

## 2. Constat sur les versions (sources datées)

- **Wine 11.0**, annoncé le **13 janvier 2026** : nouvelle architecture WoW64 annoncée comme pleinement prise en charge ; support de NTSYNC ; amélioration des mécanismes NT et graphiques. La branche de développement a poursuivi son évolution au cours de 2026. Source : https://list.winehq.org/hyperkitty/list/wine-releases@list.winehq.org/message/UL6L2GJ55VYUJ5KUMBZ3TZSXRFJ52QG6/
- **ReactOS 0.4.16**, annoncé le **29 août 2026** : améliorations installation, vidéo, audio, stockage, réseau, synchronisation de composants Wine. L'image officielle de release reste compilée avec des exports Windows Server 2003, tandis que l'intégration d'interfaces Vista+ progresse. Source : https://reactos.org/project-news/reactos-0416-released/
- ReactOS demeure déclaré **alpha** : https://github.com/reactos/reactos

## 3. Compréhension de Wine (lecture ciblée)

### 3.1 Chemin d'un exécutable Windows
1. `loader/` et `dlls/ntdll/loader.c` : démarrage, chargement PE, imports, sélection des DLL, initialisation et environnement du processus.
2. `dlls/kernelbase/`, `dlls/kernel32/`, `dlls/user32/`, `dlls/advapi32/`, `dlls/ole32/` : interfaces Win32, fenêtres, registre, services et COM.
3. `dlls/ntdll/` + `dlls/ntdll/unix/` : interfaces NT et liaison vers les mécanismes Unix. Le traitement des fichiers et de la mémoire y requiert des adaptations sémantiques fines.
4. `server/` : objets Windows partagés, handles, coordination processus/threads, files de messages, registre, attentes et synchronisation.
5. Noyau et pilotes Linux : mémoire, filesystems, réseau, GPU, entrée/sortie.

**Important :** le trajet exact d'un appel diffère selon la fonction et l'implémentation. Ne pas supposer que chaque appel Win32 passe nécessairement par le serveur Wine.

### 3.2 Points de code à lire, dans l'ordre

| Fichier / zone | Question de recherche |
|---|---|
| `dlls/ntdll/loader.c` | Comment sont chargées les DLL, résolues les importations et initialisés les processus ? |
| `dlls/ntdll/unix/process.c` | Comment Windows process/thread semantics sont-elles projetées sur Unix ? |
| `dlls/ntdll/unix/virtual.c` | Comment obtenir la granularité, les protections et les allocations de mémoire NT ? |
| `dlls/ntdll/unix/file.c` | Comment représenter les chemins Windows, partages, verrous et codes d'erreur ? |
| `dlls/ntdll/unix/server.c` | Comment les clients communiquent-ils avec wineserver ? |
| `server/object.c`, `server/handle.c`, `server/process.c`, `server/thread.c` | Objets NT, références, droits, événements et état partagé |
| `server/registry.c` | Stockage et sémantique du registre |
| `dlls/kernelbase/file.c` | Traduction de fonctions Win32 vers contrats NT |
| `dlls/win32u/` et pilotes graphiques | Fenêtres, messages, affichage et interaction graphique |
| `dlls/msi/` | Installations MSI, transactions et services dépendants |
| `dlls/ntdll/tests/`, `dlls/kernel32/tests/`, `dlls/advapi32/tests/` | Conformité : résultat, comportement, erreurs, régressions |

Mirror : https://github.com/wine-mirror/wine ; amont : https://gitlab.winehq.org/wine/wine (certains accès web automatisés peuvent être bloqués).

### 3.3 Points récents à préserver
- **WoW64** : applications 32 bits dans un environnement 64 bits ; tests distincts pour les installateurs 32 bits et les programmes 64 bits.
- **NTSYNC** : primitive de synchronisation NT dans le noyau Linux, documentée par https://docs.kernel.org/userspace-api/ntsync.html . Il ne s'agit **pas** d'un noyau NT complet.
- **Traductions graphiques** : DXVK (Direct3D 8 à 11 → Vulkan, selon versions) et VKD3D-Proton (Direct3D 12 → Vulkan) ; capacités exactes à tester avec GPU et pilotes.
- **Compatibilité historique** : versions Win9x/XP/7/10/11, mode par application ; afficher une version ne signifie pas implémenter ses API.

### 3.4 Risques Wine
- Différences de sémantique sous stress : erreurs, APC, alertable waits, synchronization, fuites handles, timer precision.
- Composants COM, RPC, shell, WMI, WinRT, WebView2 et .NET complexes.
- Installateurs personnalisés et services à privilèges élevés.
- Graphismes avancés, vidéo et interaction GPU propres au fournisseur.
- Modifications locales du fork susceptibles de compliquer les mises à jour de Wine.

## 4. Compréhension de ReactOS (lecture ciblée)

ReactOS vise la compatibilité NT, avec son propre noyau, gestion du matériel et services. Les composants majeurs du dépôt :

| Sous-arbre | Fonction principale | Utilisation raisonnable |
|---|---|---|
| `ntoskrnl/ob` | Object Manager | Étudier la sémantique des noms, handles, références et accès |
| `ntoskrnl/mm` | Memory Manager | Étudier sections, allocations et protections |
| `ntoskrnl/io/iomgr` | I/O Manager | Étudier les IRP, les interfaces pilotes et le modèle de fichiers |
| `ntoskrnl/ps` | Process/Thread | Étudier les états de processus et threads |
| `win32ss/` | Win32k / graphiques | Comprendre USER/GDI et les couches graphiques de NT |
| `drivers/` / `hal/` | Piles de drivers et abstraction matérielle | Compréhension documentaire, pas copie directe vers Linux |
| `dll/`, `base/` | DLL utilisateur et services | Comparer les sémantiques et divergences avec Wine |
| `modules/rostests/` | `apitests`, `kmtests` et tests Wine | Méthodes de vérification et cas limites |

Source principale : https://github.com/reactos/reactos ; architecture : https://reactos.org/architecture/

**Relations avec Wine :** ReactOS maintient un fork de composants Wine communiquant avec son noyau NT. La mise à jour vers Wine 10 est en cours dans ReactOS 0.4.16. Cela ne signifie ni parité complète avec Wine 11 ni compatibilité Windows 11. Source : https://reactos.org/project-news/reactos-0416-released/

**Problème graphique démontré :** l'étude ReactOS de WDDM expose les dépendances entre `win32k`, `dxgkrnl`, miniports, composition et fonctions 2D/3D. Source : https://reactos.org/blogs/investigating-wddm/

**Problème des tests :** les mainteneurs ReactOS ont rapporté que des tests anciens échouaient même sur Windows et que des problèmes d'intégration d'en-têtes existaient entre Wine et le SDK Microsoft. Source : https://reactos.org/blogs/cbialorucki-tests-2/

## 5. Référence Windows : procédure sans machine virtuelle

Deux machines physiques x86-64, l'une Windows légalement installée et l'autre Linux ; éventuellement un banc de test automatisé, des moniteurs et un serveur de collecte. Séparer réseau, sauvegarder les données et utiliser des comptes de test. Éviter d'exécuter des installateurs inconnus sur des machines personnelles ou reliées au réseau de production.

### 5.1 ISO et inventaire
- Télécharger l'ISO officielle : https://www.microsoft.com/software-download/windows11
- Conserver son édition, langue, architecture, numéro de build et somme de contrôle.
- Sur un Windows de référence, lister les éditions d'`install.wim` ou `install.esd` si présentes : `dism /Get-WimInfo /WimFile:D:\sources\install.wim` (adapter le chemin). Source : https://learn.microsoft.com/en-us/windows-hardware/manufacture/desktop/take-inventory-of-an-image-or-component-using-dism
- Cataloguer les fichiers **pour analyse**, sans les redistribuer ni les utiliser dans le produit sans droits explicites.

### 5.2 Sources Microsoft prioritaires
1. Win32 API : https://learn.microsoft.com/en-us/windows/win32/apiindex/windows-api-list
2. PE/COFF : https://learn.microsoft.com/en-us/windows/win32/debug/pe-format
3. Windows SDK : https://learn.microsoft.com/en-us/windows/apps/windows-sdk/
4. WDK et pilotes : https://learn.microsoft.com/en-us/windows-hardware/drivers/
5. WinDbg : https://learn.microsoft.com/en-us/windows-hardware/drivers/debugger
6. Process Monitor : https://learn.microsoft.com/en-us/sysinternals/downloads/procmon
7. Windows Open Specifications : https://learn.microsoft.com/en-us/openspecs/
8. Symboles Microsoft : https://learn.microsoft.com/en-us/windows-hardware/drivers/debugger/symsrv
9. Windows Installer (MSI) : https://learn.microsoft.com/en-us/windows/win32/msi/windows-installer-portal
10. COM : https://learn.microsoft.com/en-us/windows/win32/com/component-object-model--com--portal
11. Modèles WDM, KMDF, UMDF : https://learn.microsoft.com/en-us/windows-hardware/drivers/gettingstarted/choosing-a-driver-model

### 5.3 Méthode comportementale
- Construire un petit programme de test fondé sur les API publiques (licence du code créée par nous).
- Tester sur Windows de référence : relever valeurs retournées, `GetLastError`, NTSTATUS, effets de bord, permissions, comportements d'accès concurrent.
- Reproduire sous Linux + Wine avec mêmes entrées, même architecture et mêmes conditions.
- Comparer et classifier : `missing_export`, `wrong_return`, `wrong_error`, `wrong_side_effect`, `crash`, `hang`, `performance`, `driver_dependency`, `license_or_attestation`.
- Écrire un test de non-régression, corriger au meilleur niveau, relancer la suite et vérifier l'impact sur les autres applications.

## 6. Observabilité proposée

**Windows de référence** : Process Monitor (fichiers/registre/processus), WinDbg, symboles publics, outils SDK, test personnalisé, journaux système. **Linux/Wine** : canaux `WINEDEBUG`, journaux d'exécution, `strace` sur un banc isolé, analyse statique PE (ex. `llvm-readobj`, `objdump`), journaux graphiques, profilage, tests Wine. Les traces des applications peuvent contenir des informations sensibles : anonymiser et limiter la conservation.

Exemple minimal côté Linux, après installation appropriée de Wine :

```bash
wine --version
mkdir -p "$HOME/os-lab/prefixes/test-a"
WINEPREFIX="$HOME/os-lab/prefixes/test-a" wineboot -u
WINEPREFIX="$HOME/os-lab/prefixes/test-a" \
  WINEDEBUG=+loaddll,+seh wine /chemin/vers/programme.exe \
  > "$HOME/os-lab/execution-a.log" 2>&1
```

Ce code est un **exemple de procédure**, pas un test exécuté ici. Les canaux produisent parfois beaucoup de données. Ne pas lancer de programmes non fiables sur une machine contenant des données sensibles.

## 7. Structure de la base de compatibilité

Champs de base par expérience :

```
application_id; application_version; installer_hash; architecture;
windows_reference_build; linux_kernel; distro_build; wine_commit;
gpu; driver; dependencies; install_result; launch_result;
functional_tests; crashes; failing_api; failure_category;
workaround; patch_id; evidence; reviewer; timestamp
```

Échelle de résultat proposée :
- `C0` : inconnu / non testé
- `C1` : installable
- `C2` : démarre
- `C3` : scénario principal fonctionne
- `C4` : tests fonctionnels définis réussis
- `C5` : certification complète **pour ce périmètre documenté** (pas garantie universelle)

Ne jamais assimiler « installation terminée » à « logiciel compatible ».

## 8. Matrice de risques techniques

| Risque | Impact | Traitement |
|---|---|---|
| Pilote NT noyau `.sys` nécessaire | Critique | Déterminer s'il existe un pilote Linux ou une interface alternative ; sinon limitation reconnue |
| Anti-triche/DRM/attestation propriétaire | Critique | Vérifier exigences du fournisseur ; ne pas promettre un contournement |
| Incompatibilité graphique WDDM/DirectX avancée | Élevé | Adapter Wine/DXVK/VKD3D, tests GPU réels et capacités Vulkan |
| COM/.NET/WPF/WinRT incomplets | Élevé | Tests ciblés de composants, dépendances, compatibilité des versions |
| Installateur MSI/service propriétaire | Élevé | Tests d'installation, service control, privilèges et redémarrage |
| Fork Wine divergeant de l'amont | Élevé | Corrections upstream-first, versions figées, tests de rebase |
| Incompatibilité des licences GPL/LGPL et des tiers | Élevé | Audit juridique des composants et méthode de liaison avant toute distribution |
| Régression par correctif par application | Élevé | Tests croisés, activation par profil, bisect et rollback |
| Fausse déclaration « 100 % » | Critique produit | Mesure sur corpus explicite et divulgation des limites |

## 9. Plan de recherche et développement

**Phase R0 — Contrat produit** : x86-64 seulement au départ ; zéro VM côté OS ; pas de binaires Windows redistribués ; Linux conservé ; 20 à 30 applications de référence réparties en catégories. Fixer chaque version.

**Phase R1 — Inventaire du code** : figer des commits Wine/ReactOS/Proton/DXVK, générer SBOM, licences, dépendances, compile flags et inventaire API ; produire un tableau source → API → tests → statut.

**Phase R2 — Machines Windows/Linux** : environnement physique sûr et versionné ; programmes de tests Win32/NT standards ; collecte comparable ; règles de confidentialité.

**Phase R3 — Wine upstream** : compiler la version figée, établir résultat initial, analyser les bogues prioritaires et produire des correctifs vérifiables. Ne pas créer un nouvel engine tant qu'une fonction Wine existe.

**Phase R4 — Pilotes et fonctions impossibles** : analyser les dépendances au noyau NT avec les documents ReactOS/WDK ; rechercher des abstractions en espace utilisateur ou des pilotes Linux ; classer les limites restantes.

**Phase R5 — Produit OS** : gestion des préfixes, profils par application, installation contrôlée, dépannage, snapshots/rollback et intégration bureau ; tests de sécurité et de compatibilité matérielle.

Critères de sortie de R2 : le même ensemble de tests fonctionne sur Windows de référence, les résultats sont archivés avec les builds et les écarts Linux sont reproductibles. Critère de sortie de R3 : au moins une incompatibilité source corrigée et validée par test, sans régression connue sur le corpus.

## 10. Décisions d'architecture proposées

- Ne pas développer un nouveau noyau Windows ni tenter d'injecter celui de ReactOS dans Linux.
- Ne pas forker toutes les briques sans raison : **Wine d'abord ; corrections upstream-first**.
- Étudier ReactOS pour les contrats NT, tests kernel/user et analyse historique, non comme module directement transplantable.
- Préférer les pilotes Linux et traductions DirectX → Vulkan, conserver NTSYNC comme optimisation compatible.
- Documenter strictement les résultats par version de logiciel / matériel / système.
- Une conformité à 100 % **sur un ensemble de tests déclaré** est un objectif vérifiable ; une compatibilité garantie avec **tout** le catalogue Windows ne l'est pas.

## 11. Propriété intellectuelle et limites de cette étude

Ne pas exploiter les fuites du code Windows ni réutiliser du code propriétaire sans autorisation. Respecter les licences Windows, Wine, ReactOS et celles des dépendances. Consulter un juriste compétent pour les exceptions d'interopérabilité selon les pays de développement et de distribution. Source : https://reactos.org/intellectual-property-guideline/ ; avertissement contributions https://github.com/reactos/reactos .

Cette étude s'appuie sur des **sources officielles et des extraits de code consultés**, mais **n'est pas un audit ligne par ligne** de millions de lignes, ni une preuve de compatibilité effective d'applications comme Revit ou AutoCAD. Toute revendication de compatibilité nécessite une campagne réelle sur les versions exactes des logiciels et équipements.
