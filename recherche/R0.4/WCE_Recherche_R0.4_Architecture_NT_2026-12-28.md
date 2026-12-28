# WCE — R0.4 Architecture NT, ABI et pilotes
**Date : 28 décembre 2026.** Successeur du rapport R0.3. Projet indépendant de JarvisOS, Linux x86-64, sans Windows invité ni machine virtuelle nécessaire à l'exécution. Windows physique réservé au laboratoire de référence.

## Résumé de qualification
- 26 fichiers récupérés et examinés de manière ciblée : 15 Wine 11.0, 2 Wine 11.18, 7 ReactOS 0.4.16, 2 Linux v6.18 (inventaire ci-dessous).
- Analyse structurale de deux fichiers d'exports NTOSKRNL, confirmée par lecture de quelques implémentations.
- 5 cas de conventions d'appel exécutés deux fois sur GNU/Linux x86-64 par GCC 14.2.0 ; 10/10 observations positives (5/5 à -O0, 5/5 à -O2). Programme ELF, pas Windows/PE, pas Wine, pas validation du moteur complet.
- Wine, MinGW cross et /dev/ntsync non détectés sur le banc local ; R1 Windows/Linux non exécutée. Aucune modification upstream, aucun pilote tiers chargé, aucune exception à nos contraintes.
- R0.4 : recherche initiale de ces sous-domaines ; audit exhaustif NT et qualification des pilotes à poursuivre.

## 1. Contrats Windows NT et choix d'architecture
Windows sépare mode utilisateur et noyau : l'exécutif regroupe notamment objets, processus, mémoire, entrées-sorties et configuration. Les routines Nt/Zw ont des sémantiques différentes en mode noyau (validation/provenance des paramètres). Ne pas assimiler Wine NTDLL à un noyau NT et ne pas donner de privilèges Linux aux exécutables Windows.
Cartographie :
| Contrat | Composant principal | Décision |
|---|---|---|
| PE / PE32+ | Wine NTDLL loader et WoW64 | conserver ; analyser les binaires avec parseur borné, pas de lancement implicite |
| ABI x64 | Wine thunks et compilateur | réutiliser ; qualifier entier, FP, callbacks, agrégats, déroulement pile |
| Services NT | NTDLL/unix et WineServer | conserver la frontière ; corriger écarts prouvés |
| Handles / Ob | Wine server/handle.c | préserver identité, durée de vie, droits, duplication, héritage |
| PEB/TEB, processus | Wine ntdll/unix/thread.c et processus | tester TLS, contextes 32/64, terminaison |
| Mémoire virtuelle | Wine virtual.c et wow64/virtual.c | réserver / commit / decommit / release, alignement, protections, sections |
| Exceptions | Wine ntdll/unix/signal_x86_64.c, exception.c | signal Linux vers exception Windows ; valider ordre VEH/SEH et déroulement |
| Registre | WineServer et ntdll tests | isoler les préfixes ; vérifier vues 32/64 et partage documenté |
| I/O | Wine file.c, server/device.c, ntoskrnl.exe | conserver sémantique partage, suppression, opérations asynchrones |
| Sécurité NT | Wine server/token.c | préserver SID, DACL, privilèges et erreurs ; ajouter contrôle hôte indépendant |
| Synchronisation | WineServer/NTSYNC | décision R0.3 inchangée |

Le chargement PE doit traiter imports, exports, relocations, TLS et métadonnées d'exceptions. Le format MZ ne prouve pas qu'un binaire est un PE Windows pris en charge. binfmt_misc peut ouvrir un interpréteur, mais ne fournit ni ABI ni API ; préférer un lanceur WCE explicite et contrôlé initialement.

## 2. Différences structurantes
- ABI Microsoft x64 : RCX/RDX/R8/R9 pour les premiers paramètres entiers/positions, espace réservé de 32 octets, règles de sauvegarde et données unwind différentes. ABI System V : RDI/RSI/RDX/RCX/R8/R9 pour entiers, conventions flottantes et agrégats différentes. Ne pas confondre deux ABI partageant le jeu d'instructions x86-64.
- Types Windows LLP64 (long 32 bits, pointeur 64 bits) et Linux LP64 : sérialisation et structures doivent avoir des tailles explicites. WoW64 doit traiter pointeurs, vues de registre, redirection fichier et structures.
- Mémoire : réserver n'est pas committer ; Windows expose des états et protections distincts. Linux mmap/mprotect/userfaultfd sont des mécanismes hôtes, aucun n'est à lui seul l'équivalent complet.
- I/O : Windows impose les modes de partage par ouverture ; des ouvertures incompatibles doivent échouer, contrairement à une simple traduction open/unlink POSIX. Ne pas promettre équivalence NTFS sur ext4/btrfs sans tests. Vérifier flux alternatifs, réanalyse, casse, renames et partage.
- Sécurité : l'émulation de droits Windows est nécessaire au comportement, mais ne doit jamais augmenter les droits réels sur l'hôte ; sandbox par application, permissions explicites, no_new_privs, LSM/Landlock/seccomp lorsque compatibilité prouvée, filtrage D-Bus et accès périphériques.

## 3. Pilotes : résultat nouveau
Wine 11.0 contient ntoskrnl.exe, pnp.c, programmes/winedevice et server/device.c, ainsi que des tests de pilotes. Distinguer l'hébergement de certaines fonctions de pilotes d'une exécution réelle et arbitraire en ring 0 Linux. ReactOS contient une implémentation alternative des objets, IRP, processus, mémoire et sécurité : référence et tests, pas fusion du noyau.
Microsoft WDM/WDF : DriverEntry, IRP, pile de périphériques, complétion, annulation, PnP, énergie ; IRQL impose des règles de blocage et d'accès mémoire. Les pilotes GPU, stockage, noyau de sécurité et ceux exigeant un environnement matériel NT complet sont hors périmètre de la première version.
Stratégie : pilotes Linux natifs ; adaptateurs Windows au niveau API/device pour matériel pris en charge ; expérimentation de pilotes logiciels de test autorisés et isolés via le chemin Wine existant, aucun accès brut arbitraire au matériel ; signaler proprement les cas non supportés. Pas de pilotes inconnus exécutés comme modules Linux. Pas de contournement de protections, DRM, anti-cheat ou de politiques de sécurité. Exiger coopération éditeur si nécessaire.

### Comparaison statique des exports de NTOSKRNL
Méthode : lignes déclaratives commençant par @ dans le fichier .spec ; catégorie stub explicite vs autres déclarations. Il s'agit de déclarations, non de symboles uniques, implémentations fonctionnelles, couverture Windows ou résultats d'exécution.
| Version | Déclarations | stub explicite | Autres |
|---|---:|---:|---:|
| Wine 11.0 | 1710 | 743 | 967 |
| Wine 11.18 | 1716 | 726 | 990 |
17 noms précédemment déclarés stub ont une déclaration non-stub sans déclaration stub correspondante dans 11.18. Une déclaration non-stub peut toujours pointer vers une fonction factice. Exemple vérifié : KeRegisterBugCheckCallback contient un stub retournant TRUE ; MmGetVirtualForPhysical est explicitement semi-stub ; MmMapIoSpace est un stub ; MmGetPhysicalMemoryRanges synthétise une plage plutôt que les véritables plages matérielles. FsRtlGetFileSize effectue en revanche une requête de métadonnées et retourne le résultat ; à qualifier par test. PsGetProcessPeb renvoie un champ PEB ; ce n'est pas la preuve d'une équivalence complète.
Transitions observées : FsRtlGetFileSize, IoGetRequestorProcessId, IoThreadToProcess, KeCapturePersistentThreadState, KeDeregisterBugCheckReasonCallback, KeRegisterBugCheckCallback, KeRegisterBugCheckReasonCallback, MmGetPhysicalMemoryRanges, MmGetVirtualForPhysical, PsDereferencePrimaryToken, PsGetContextThread, PsGetProcessCreateTimeQuadPart, PsGetProcessImageFileName, PsGetProcessPeb, PsGetProcessSessionId, PsGetThreadProcess, PsReferencePrimaryToken.
Conclusion : aucune métrique de compatibilité ne doit être basée uniquement sur le nombre d'exports ou les noms résolus. Classification distincte ABSENT, STUB, PARTIAL (preuve source), IMPLEMENTED_UNTESTED, VERIFIED, REGRESSION, BLOCKED ; seule une preuve expérimentale sur le scénario autorise VERIFIED.

## 4. Précédents de recherche
Longene/Linux Unified Kernel : projet GPLv2 pré-alpha, dernière mise à jour SourceForge indiquée en 2016 ; tentative de couche NT dans Linux. Étude historique, pas de réutilisation de modifications noyau anciennes en production.
WSL 1 : précédent inverse de traduction sans noyau Linux complet ; Microsoft indique que WSL 2 a une compatibilité d'appels système supérieure grâce à une VM. Notre contrainte interdit cette dernière approche, ce qui implique une recherche ciblée sur les écarts sémantiques.
Wine 11.18 : piste upstream, pas adoption automatique d'une version de développement. Comparer une version stable qualifiée et un candidat strictement épinglé.

## 5. Expérience ABI réellement exécutée
Source originale séparée : WCE_R0.4_abi_probe.c (SHA-256 d30cbc702b6a9ff170e8c2d23b53e12b9c7cfeb30cdd75af4e6b11ac453e6624).
Hôte : Linux 6.18.64 x86_64 ; GCC Debian 14.2.0-19 ; pas de Windows invité. Options : -std=c11 -Wall -Wextra -Werror -O0 puis -O2. Fonctions non inline/noclone et entrées volatiles ; attributs ms_abi / sysv_abi.
| Cas | -O0 | -O2 |
|---|---|---|
| SysV → MS, 6 entiers et paramètres sur pile | PASS | PASS |
| MS → SysV, 6 entiers | PASS | PASS |
| Entiers / flottants mélangés | PASS | PASS |
| Callback MS typé | PASS | PASS |
| Retour d'agrégat | PASS | PASS |
Le désassemblage optimisé confirme l'appel réel sysv_six depuis ms_to_sysv, transfert de registres et sauvegarde/restauration xmm6 à xmm15. Exécutables ELF dynamiques ; ce n'est pas une exécution PE ni une implémentation Wine. SHA-256 des deux ELF : da38bd4e49fa24075b53a840222ad17c2dfb44701d5d8770c78f280022832f6c (-O0) ; a440d9b3d7e8755fee0e58b8bb4004956a327091a7431dfa0a7eb42c3d5c5c44 (-O2).
Reproduction : gcc -std=c11 -Wall -Wextra -Werror -O2 WCE_R0.4_abi_probe.c -o abi_probe && ./abi_probe

## 6. Extension R1-NT proposée
| Identifiant | Cas d'essai cible | Critère |
|---|---|---|
| NT01 | PE32/PE32+ imports relocations | résultats d'exécution identiques, rejet sûr des PE malformés |
| NT02 | ABI, callbacks, types LLP64 | signatures et résultats identiques |
| NT03 | objets/handles | droits, duplication, fermeture et durée de vie |
| NT04 | PEB/TEB et TLS | isolement par thread, redirection 32/64 |
| NT05 | mémoire | reserve/commit/decommit/release, protections et alignement |
| NT06 | sections et partage | cohérence et droits des vues mappées |
| NT07 | SEH/VEH | ordre et contexte d'exception conformes |
| NT08 | processus et threads | création, héritage, terminaison, code retour |
| NT09 | fichier | partage/exclusivité, renames/suppression, erreur attendue |
| NT10 | registre | vues 32/64, clés partagées, persistance |
| NT11 | jetons et ACL | refus, duplication, droits ; aucun élargissement hôte |
| NT12 | I/O asynchrone | complétion et annulation, résultat/ordre conformes |
| NT13 | pilote synthétique | test autorisé sur banc isolé ; IRP et complétion, aucune I/O matérielle brute |
| NT14 | cas non pris en charge | diagnostic explicite, pas de faux succès |
| NT15 | sandbox | refus d'accès hôte non autorisé, pas d'escalade |
Précision : R1-S de R0.3 reste ouvert ; ces nouveaux cas étendent, ne remplacent pas R1-S. Aucun test NT ci-dessus n'a été validé par double banc. Première qualification : version Windows exact, binaire PE signé/haché, Wine candidat/stable, mêmes scénarios ; statuts et effets observables comparables. Pas de copie de code Windows propriétaire, provenance des dépendances, règles de contribution amont, licences auditées.

## 7. Références de spécification et projets
- https://learn.microsoft.com/en-us/windows-hardware/drivers/kernel/windows-kernel-mode-executive-support-library
- https://learn.microsoft.com/en-us/windows-hardware/drivers/kernel/using-nt-and-zw-versions-of-the-native-system-services-routines
- https://learn.microsoft.com/en-us/windows-hardware/drivers/wdf/wdm-concepts-for-kmdf-drivers
- https://learn.microsoft.com/en-us/windows-hardware/drivers/kernel/dispatch-routines-and-irqls
- https://learn.microsoft.com/en-us/cpp/build/x64-calling-convention
- https://gitlab.com/x86-psABIs
- https://gcc.gnu.org/onlinedocs/gcc-4.7.4/gcc/Function-Attributes.html
- https://learn.microsoft.com/en-us/windows/win32/debug/pe-format/
- https://learn.microsoft.com/en-us/windows/win32/Memory/page-state
- https://learn.microsoft.com/en-us/windows/win32/debug/structured-exception-handling
- https://learn.microsoft.com/en-us/windows/desktop/Debug/vectored-exception-handling
- https://learn.microsoft.com/en-us/windows/win32/SecAuthZ/how-dacls-control-access-to-an-object
- https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-createfilew
- https://learn.microsoft.com/en-us/windows/desktop/WinProg64/wow64-implementation-details
- https://learn.microsoft.com/en-us/windows/win32/WinProg64/registry-redirector
- https://docs.kernel.org/userspace-api/no_new_privs.html
- https://docs.kernel.org/userspace-api/landlock.html
- https://sourceforge.net/projects/longene/
- https://learn.microsoft.com/en-us/windows/wsl/compare-versions
- https://www.winehq.org/news/9

## 8. Inventaire des 26 fichiers consultés
SHA Git de blobs, pas SHA-256 des binaires. Lecture ciblée des symboles et blocs pertinents ; inventaire ne signifie pas audit complet ligne-à-ligne de tous les fichiers.
| Source versionnée | SHA blob Git | Lignes retournées |
|---|---|---:|
| [wine-mirror/wine/blob/wine-11.0/dlls/ntdll/unix/signal_x86_64.c](https://github.com/wine-mirror/wine/blob/wine-11.0/dlls/ntdll/unix/signal_x86_64.c) | `62be4809aaa05b58e1bb835cec1db5691e4440c6` | 3476 |
| [wine-mirror/wine/blob/wine-11.0/dlls/ntdll/exception.c](https://github.com/wine-mirror/wine/blob/wine-11.0/dlls/ntdll/exception.c) | `691781017a2e4a017a522b52707c67284dd1782b` | 1001 |
| [wine-mirror/wine/blob/wine-11.0/dlls/wow64/syscall.c](https://github.com/wine-mirror/wine/blob/wine-11.0/dlls/wow64/syscall.c) | `64d445af09082ba02b5575a8bf00124066672443` | 1548 |
| [wine-mirror/wine/blob/wine-11.0/dlls/wow64/virtual.c](https://github.com/wine-mirror/wine/blob/wine-11.0/dlls/wow64/virtual.c) | `207c13d4cd9cd57ec56b8460da3680fa44b857b6` | 914 |
| [wine-mirror/wine/blob/wine-11.0/server/handle.c](https://github.com/wine-mirror/wine/blob/wine-11.0/server/handle.c) | `ddcf03accb2d81b065a453e8ddfeb674b4398543` | 968 |
| [wine-mirror/wine/blob/wine-11.0/server/token.c](https://github.com/wine-mirror/wine/blob/wine-11.0/server/token.c) | `5ce7298211ef9c6cda3e8b071059893d7424c720` | 1633 |
| [wine-mirror/wine/blob/wine-11.0/dlls/ntoskrnl.exe/ntoskrnl.c](https://github.com/wine-mirror/wine/blob/wine-11.0/dlls/ntoskrnl.exe/ntoskrnl.c) | `b3f45751b99e08f6d8ecf29f0276d126ad4e97a1` | 4716 |
| [wine-mirror/wine/blob/wine-11.0/dlls/ntoskrnl.exe/pnp.c](https://github.com/wine-mirror/wine/blob/wine-11.0/dlls/ntoskrnl.exe/pnp.c) | `56e378cf77069e79c0096c1ad440adf89896d5bb` | 1572 |
| [wine-mirror/wine/blob/wine-11.0/programs/winedevice/device.c](https://github.com/wine-mirror/wine/blob/wine-11.0/programs/winedevice/device.c) | `8f816c2c0ecf3c2234ea5d0c2f5a097c17ca884b` | 162 |
| [wine-mirror/wine/blob/wine-11.0/dlls/ntoskrnl.exe/tests/driver.c](https://github.com/wine-mirror/wine/blob/wine-11.0/dlls/ntoskrnl.exe/tests/driver.c) | `f30c340e9bd9026aca2cd287252bcfbcef88e3a4` | 3032 |
| [reactos/reactos/blob/0.4.16/ntoskrnl/ob/obhandle.c](https://github.com/reactos/reactos/blob/0.4.16/ntoskrnl/ob/obhandle.c) | `530e32fbfaf6d11508ae149be41eec4fd31d6638` | 3532 |
| [reactos/reactos/blob/0.4.16/ntoskrnl/io/iomgr/irp.c](https://github.com/reactos/reactos/blob/0.4.16/ntoskrnl/io/iomgr/irp.c) | `c6316c83f7f49a5e043f4615c5027887ed79c2c4` | 2016 |
| [reactos/reactos/blob/0.4.16/ntoskrnl/mm/ARM3/virtual.c](https://github.com/reactos/reactos/blob/0.4.16/ntoskrnl/mm/ARM3/virtual.c) | `39eb0daa2d610e5b4531f755000d580ccf527ca7` | 5726 |
| [reactos/reactos/blob/0.4.16/ntoskrnl/ps/process.c](https://github.com/reactos/reactos/blob/0.4.16/ntoskrnl/ps/process.c) | `0e6f112a53b5d9059debc00de6555ec36f06b2f3` | 1619 |
| [reactos/reactos/blob/0.4.16/ntoskrnl/se/accesschk.c](https://github.com/reactos/reactos/blob/0.4.16/ntoskrnl/se/accesschk.c) | `ad931da38fb81f3e34af02ba645cde9792461e31` | 2328 |
| [reactos/reactos/blob/0.4.16/ntoskrnl/io/iomgr/driver.c](https://github.com/reactos/reactos/blob/0.4.16/ntoskrnl/io/iomgr/driver.c) | `34a6b0ca642ccaff2448a1bbe79f9d1fa53aae3f` | 2232 |
| [wine-mirror/wine/blob/wine-11.0/dlls/ntoskrnl.exe/ntoskrnl.exe.spec](https://github.com/wine-mirror/wine/blob/wine-11.0/dlls/ntoskrnl.exe/ntoskrnl.exe.spec) | `4426e5066e01966b5bedb9f9075818e1dea6c2a8` | 1718 |
| [wine-mirror/wine/blob/wine-11.18/dlls/ntoskrnl.exe/ntoskrnl.exe.spec](https://github.com/wine-mirror/wine/blob/wine-11.18/dlls/ntoskrnl.exe/ntoskrnl.exe.spec) | `d06f73253a0515bbe010afa822cbcd030f3e35df` | 1724 |
| [wine-mirror/wine/blob/wine-11.0/server/device.c](https://github.com/wine-mirror/wine/blob/wine-11.0/server/device.c) | `3eed74343e557cacb022d7b4ca77fc31f59df278` | 1172 |
| [wine-mirror/wine/blob/wine-11.0/dlls/ntdll/unix/thread.c](https://github.com/wine-mirror/wine/blob/wine-11.0/dlls/ntdll/unix/thread.c) | `24cd05877b42a144cf04d6df0d22f1a3d84ca909` | 2746 |
| [wine-mirror/wine/blob/wine-11.0/dlls/ntdll/tests/reg.c](https://github.com/wine-mirror/wine/blob/wine-11.0/dlls/ntdll/tests/reg.c) | `386e3249fb93decbc994044c22a87087107ed217` | 3196 |
| [wine-mirror/wine/blob/wine-11.0/dlls/ntdll/tests/exception.c](https://github.com/wine-mirror/wine/blob/wine-11.0/dlls/ntdll/tests/exception.c) | `1de3617ef891cd437f14b0e71292165779cfa9bd` | 12661 |
| [wine-mirror/wine/blob/wine-11.18/dlls/ntoskrnl.exe/ntoskrnl.c](https://github.com/wine-mirror/wine/blob/wine-11.18/dlls/ntoskrnl.exe/ntoskrnl.c) | `6738027e757aaf06c3245d43af48bfd4512c1b90` | 5126 |
| [reactos/reactos/blob/0.4.16/ntoskrnl/io/iomgr/iofunc.c](https://github.com/reactos/reactos/blob/0.4.16/ntoskrnl/io/iomgr/iofunc.c) | `64b692ea2aab206776ceef07cdf62b795760bc5a` | 4647 |
| [torvalds/linux/blob/v6.18/Documentation/admin-guide/binfmt-misc.rst](https://github.com/torvalds/linux/blob/v6.18/Documentation/admin-guide/binfmt-misc.rst) | `59cd902e35497468f29f68b112f579f9b5de002b` | 152 |
| [torvalds/linux/blob/v6.18/Documentation/admin-guide/mm/userfaultfd.rst](https://github.com/torvalds/linux/blob/v6.18/Documentation/admin-guide/mm/userfaultfd.rst) | `e5cc8848dcb39f5f129c110eea36ed5d1bcdc1c9` | 431 |

## 9. Prochaines étapes
R0.5 : COM/DCOM/RPC, .NET Framework/moderne, WinRT/UWP/MSIX, services, WebView2, WMI, Office et applications professionnelles, sur références spécifiques. En parallèle, élaborer/exécuter le banc PE Windows/Linux de R1 quand les outils et machines sont disponibles. Aucun taux de compatibilité global annoncé.

