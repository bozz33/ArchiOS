# WCE — audit source R0.3
Date : 28 décembre 2026. Projet : système Linux compatible applications Windows, distinct de JarvisOS.
Statut : audit statique ciblé terminé ; qualification fonctionnelle R1 ouverte.

## Contraintes
- Aucun système Windows invité, aucune VM requise à l'exécution des logiciels.
- Windows physique de référence uniquement pour les mesures différentielles du laboratoire.
- Objectif de compatibilité maximale, aucun taux universel démontré.
- Départ x86-64 ; choix de distribution et de noyau à qualifier.

## Bilan vérifiable
21 fichiers récupérés : 12 Wine 11.0, 4 Linux v6.18, 4 fichiers de ReactOS 0.4.16 et 1 README ReactOS master (contexte, non inclus dans la référence figée).
8 assertions statiques de présence et de liaison source réussies. Il ne s'agit ni de tests unitaires compilés, ni de preuves de compatibilité applicative.
Deux chemins tentés non disponibles (README Wine sous ce chemin, ntsync.c sous ntdll/unix) ; la bonne implémentation NTSYNC dans Wine a été localisée dans sync.c et server/inproc_sync.c.
Hôte de renseignement : Linux 6.18.64 x86-64 ; gcc présent ; Wine, compilateurs MinGW et /dev/ntsync non détectés. Aucun programme Windows lancé, aucun changement noyau ni correctif upstream réalisé.

| ID | Vérification de présence dans les sources | Résultat |
|---|---|---|
| ST01 | Wine: chargement et résolution des imports | PASS |
| ST02 | Wine: protocole du serveur processus et objets | PASS |
| ST03 | Wine: chemin NTSYNC et retour serveur | PASS |
| ST04 | WineServer: accès au périphérique NTSYNC | PASS |
| ST05 | Linux: opérations d’attente et abandon | PASS |
| ST06 | Linux: 11 groupes de tests NTSYNC | PASS |
| ST07 | ReactOS: implémentation des attentes NT | PASS |
| ST08 | ReactOS: catalogue de tests API mémoire, registre, fichiers | PASS |

## Architecture et décisions proposées
1. Garder les composants Wine PE loader, NTDLL, KernelBase, WineServer, WoW64, COM et MSI : éviter les implémentations parallèles non justifiées.
2. Conserver WineServer comme gestionnaire des objets et processus. Le chemin d'optimisation NTSYNC utilise des descripteurs obtenus auprès du serveur ; les chemins non pris en charge conservent un repli WineServer. Un appel qui retourne une erreur réelle ne doit pas être silencieusement rejoué.
3. NTSYNC ne représente que des primitives de synchronisation NT : le noyau Linux n'est pas un noyau Windows NT. Garder le pilote amont non modifié tant qu'une divergence reproductible ne prouve pas la nécessité d'un correctif.
4. Tirer parti des tests Linux existants (11 groupes : états de sémaphore, mutex, événements manuels et automatiques, wait-any, wait-all, réveils any/all, alertes any/all, stress).
5. Étudier ReactOS comme source indépendante de connaissances NT et catalogue de tests ; ne pas fusionner son noyau avec Linux, ni transplanter du code sans vérifier son environnement et ses licences.
6. Notre WCE propre est d'abord le gestionnaire d'exécution, profils versionnés, dépendances licites, isolation, intégration desktop et laboratoire de tests. Utiliser les API Wine existantes. Une correction du moteur doit être justifiée par un écart, accompagnée d'un test et proposée en amont si possible.
7. Maintenir trois canaux de versions : stable qualifié, candidat, expérimental. Une application conserve le moteur qualifié ; retour arrière si régression. Conserver les licences, notices et la provenance des composants.

## Premier chantier R1 : synchronisation
Même binaire PE sur Windows physique de référence et Wine sur Linux ; comparaison NTSYNC disponible/indisponible (prouver le chemin effectivement sélectionné). Ne pas comparer uniquement un code de sortie global.
| Identifiant | Cas | Observations attendues |
|---|---|---|
| R1-S01 | Événement manuel | reste signalé après attente puis se réinitialise sur demande |
| R1-S02 | Événement automatique | consommation unique du signal |
| R1-S03 | Sémaphore | bornes, restitution et erreurs de dépassement |
| R1-S04 | Mutex récursif | acquisition répétée et libérations correspondantes |
| R1-S05 | Mutex abandonné | code d'abandon et propriété réattribuée |
| R1-S06 | WaitAny | index le plus bas si plusieurs objets sont déjà signalés |
| R1-S07 | WaitAll | aucune acquisition partielle avant satisfaction collective |
| R1-S08 | Délai relatif/absolu | code de retour et plage temporelle mesurée |
| R1-S09 | Attente alertable | interruption APC et état de l'objet |
| R1-S10 | Stress concurrent | aucune fuite de descripteur, aucun deadlock sous limite |
| R1-S11 | Permissions des handles | accès refusé conservé, pas de repli qui masque l'erreur |
| R1-S12 | Repli sans NTSYNC | résultat fonctionnel équivalent sur cas supportés |

Ne pas qualifier le comportement en fermant un handle au milieu d'une attente quand la documentation Windows le définit comme indéterminé. Les temps et identifiants variables doivent être normalisés ; les erreurs, codes de retour, états et transitions restent comparables. Seuils de durée à calibrer après la première mesure et avant le benchmark définitif.

### Critères d'admission
- R1-S01 à S12 : résultats réels sur Windows et Linux, preuves du chemin, aucun écart non expliqué sur le périmètre retenu.
- Tests noyau Linux NTSYNC disponibles et exécutés sur banc autorisé ; conclusions distinctes de celles sur Wine.
- Trois répétitions de validation fonctionnelle au minimum ; charge concurrente et mesures de performance traitées séparément.
- Conserver SHA-256 du binaire, versions, paramètres, configuration NTSYNC, stdout/stderr, code retour et environnement.
- Avant un patch : écart reproductible. Après : test ciblé rouge-vert et non-régression ; aucun résultat fabriqué.

## Sources de spécifications
- https://docs.kernel.org/userspace-api/ntsync.html
- https://www.winehq.org/news/2026011301
- https://learn.microsoft.com/en-us/windows/win32/api/synchapi/nf-synchapi-waitformultipleobjectsex
- https://learn.microsoft.com/en-us/windows/win32/api/synchapi/nf-synchapi-waitformultipleobjects
- https://reactos.org/project-news/reactos-0416-released/
- ReactOS 0.4.16 : commit 51bfc7037359b594876a349b46b992e363e79838.

## Inventaire du code effectivement consulté
Les SHA ci-dessous sont des SHA de blobs Git, pas des SHA-256 de binaires. Les liens versionnés sont les sources de travail, le README ReactOS master est uniquement contextuel.

| Fichier | SHA blob Git | Lignes retournées |
|---|---|---:|
| [wine-mirror/wine/blob/wine-11.0/dlls/ntdll/loader.c](https://github.com/wine-mirror/wine/blob/wine-11.0/dlls/ntdll/loader.c) | `c5c34935efd8fb2f4641f09299a82e1be194187b` | 4940 |
| [wine-mirror/wine/blob/wine-11.0/server/protocol.def](https://github.com/wine-mirror/wine/blob/wine-11.0/server/protocol.def) | `0ac64297026d33d63364f06dc0fc085e64dc9acd` | 4274 |
| [wine-mirror/wine/blob/wine-11.0/dlls/ntdll/unix/sync.c](https://github.com/wine-mirror/wine/blob/wine-11.0/dlls/ntdll/unix/sync.c) | `e59f2113f5ac99d8e0a5c20b2bce54f99db24f9e` | 3721 |
| [wine-mirror/wine/blob/wine-11.0/dlls/ntdll/tests/sync.c](https://github.com/wine-mirror/wine/blob/wine-11.0/dlls/ntdll/tests/sync.c) | `dcbb8b18c3fc4aeeb3c51c3270d96260e5de5391` | 1487 |
| [wine-mirror/wine/blob/wine-11.0/dlls/ntdll/unix/virtual.c](https://github.com/wine-mirror/wine/blob/wine-11.0/dlls/ntdll/unix/virtual.c) | `111849dc96655c444dd0aaf0969e34ce63d966a3` | 7170 |
| [wine-mirror/wine/blob/wine-11.0/dlls/ntdll/unix/file.c](https://github.com/wine-mirror/wine/blob/wine-11.0/dlls/ntdll/unix/file.c) | `42c82531051d46bebff9d9614df1c7afc4ab591e` | 7846 |
| [wine-mirror/wine/blob/wine-11.0/dlls/kernelbase/process.c](https://github.com/wine-mirror/wine/blob/wine-11.0/dlls/kernelbase/process.c) | `3656e40280d80d86a5684df45eb4e4ddf78df6d4` | 1877 |
| [wine-mirror/wine/blob/wine-11.0/server/inproc_sync.c](https://github.com/wine-mirror/wine/blob/wine-11.0/server/inproc_sync.c) | `a291d10aa2a23e7d03613405d3e6cbd19197b6b2` | 308 |
| [wine-mirror/wine/blob/wine-11.0/server/registry.c](https://github.com/wine-mirror/wine/blob/wine-11.0/server/registry.c) | `bb7897ef731fa5171940ba84b39bff55e0227504` | 2449 |
| [wine-mirror/wine/blob/wine-11.0/dlls/msi/msi.c](https://github.com/wine-mirror/wine/blob/wine-11.0/dlls/msi/msi.c) | `6edee9c81852f867a6029c3c7e0325f493ff8ecc` | 4375 |
| [wine-mirror/wine/blob/wine-11.0/programs/services/services.c](https://github.com/wine-mirror/wine/blob/wine-11.0/programs/services/services.c) | `dff3cd60040e9bbbf03ae0e3f1d91a44c1704d61` | 1338 |
| [wine-mirror/wine/blob/wine-11.0/dlls/combase/combase.c](https://github.com/wine-mirror/wine/blob/wine-11.0/dlls/combase/combase.c) | `34a9a42dc2a7992f026caa8df8929845f0a0fc95` | 3467 |
| [torvalds/linux/blob/v6.18/include/uapi/linux/ntsync.h](https://github.com/torvalds/linux/blob/v6.18/include/uapi/linux/ntsync.h) | `6d06793512b150a80018618b698537a0e3793e54` | 59 |
| [torvalds/linux/blob/v6.18/drivers/misc/ntsync.c](https://github.com/torvalds/linux/blob/v6.18/drivers/misc/ntsync.c) | `999026a1ae0485763da7dbe8f263f83ca2fd01e5` | 1219 |
| [torvalds/linux/blob/v6.18/tools/testing/selftests/drivers/ntsync/ntsync.c](https://github.com/torvalds/linux/blob/v6.18/tools/testing/selftests/drivers/ntsync/ntsync.c) | `3aad311574c44eaab5ee832df267fc3fe485bbc6` | 1344 |
| [torvalds/linux/blob/v6.18/drivers/misc/Kconfig](https://github.com/torvalds/linux/blob/v6.18/drivers/misc/Kconfig) | `b9c11f67315f0bc0b5a4a4100ebd315fac25927e` | 665 |
| [reactos/reactos/blob/master/README.md](https://github.com/reactos/reactos/blob/master/README.md) | `db833c41a5eda29d1b1b7f90fa3472996add33cc` | 100 |
| [reactos/reactos/blob/0.4.16/ntoskrnl/ke/wait.c](https://github.com/reactos/reactos/blob/0.4.16/ntoskrnl/ke/wait.c) | `bc9b4e3115ba33ad1e16155387243699777c90dd` | 911 |
| [reactos/reactos/blob/0.4.16/ntoskrnl/ob/obwait.c](https://github.com/reactos/reactos/blob/0.4.16/ntoskrnl/ob/obwait.c) | `7c7cabfa27bd1799510005ae28c47c3b435c5eb6` | 635 |
| [reactos/reactos/blob/0.4.16/ntoskrnl/config/ntapi.c](https://github.com/reactos/reactos/blob/0.4.16/ntoskrnl/config/ntapi.c) | `ba456908e3f9ea60178b533e7f407d23b3a7ac5c` | 1954 |
| [reactos/reactos/blob/0.4.16/modules/rostests/apitests/ntdll/CMakeLists.txt](https://github.com/reactos/reactos/blob/0.4.16/modules/rostests/apitests/ntdll/CMakeLists.txt) | `71f8ec4af7e4d9e27f83393ebffcdbd33bd317da` | 215 |

## Statut et suite
R0.3 statique clos pour ces sources ciblées. R1-S réelle non exécutée. Pas de certification de compatibilité ni de modification de code source. La prochaine étape est de retrouver le kit R0 existant et de lancer R1-S sur des bancs physiques Windows et Linux autorisés, avec Wine 11 et NTSYNC effectivement accessibles.

