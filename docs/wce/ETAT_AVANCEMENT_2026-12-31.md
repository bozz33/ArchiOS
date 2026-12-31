# ArchiOS — État du moteur WCE et travaux restants

**Date du relevé :** 2026-12-31  
**Sources vérifiées :** branches `main` et `recherche` ; rapports R1-S, R2.3-J/K, R0.6/R0.7 ; ADR-0001.  
**Statut :** prototypes de compatibilité prouvés sur des cas ciblés, moteur intégré non livré.

## 1. Objectif

WCE (Windows Compatibility Engine) orchestre les technologies de compatibilité Windows sur le noyau Linux natif d'ArchiOS ; aucune VM Windows n'est nécessaire en production. L'architecture retenue est **x86-64 en premier**, **ARM64 ultérieurement**, Fedora Atomic/Kinoite 45 comme prototype S0/S1, Plasma 6/KWin/Wayland, contrôleur Rust, GUI Qt/QML. Il s'agit de décisions de développement, pas d'une image système déjà qualifiée.

## 2. État des preuves

| Domaine | Ce qui a été démontré ou versionné | Limite |
|---|---|---|
| Synchronisation Win32 | R1-S : 84 assertions × 3 répétitions = 252/252 comparaisons ciblées entre Windows Server 2025 et Wine 9.0 dans des VM | NTSYNC S12, Win11.x et matériel physique non validés par cette campagne |
| Applications Windows | R2 : 7-Zip 26.02 x64 et chemins réels testés ; travail Wine 11.0 / 12.0-rc3 | Pas de matrice de logiciels métiers ou d'installateurs |
| Glisser-déposer entrant | Correctifs et observations R2.2/R2.3 X11 | Contrats non qualifiés sur tous compositeurs |
| XDND sortant | R2.3-C…J : fichiers physiques, Unicode ciblé, fichiers virtuels ZIP et chemin vers PCManFM Wayland/Mutter | Prototypes Wine, restrictions de cas, images non intégrées |
| Reprise après annulation | R2.3-J : 4/4 reprises ordinaires + 4/4 répétitions Échap, deux annulations maintenues | Souris synthétique, Mutter+libfm corrigée, mécanismes non exhaustifs |
| Contrôle sécurité XDND | `main/wce/tests/dnd` : validateurs, snapshot, protocole, CI Linux/Windows ; `recherche/R2.3/K` : 25 tests du modèle de génération et de réponses tardives | Les 25 tests K sont des modèles Python et **non** des essais Wine concurrents |
| Nettoyage | Superviseur expérimental R2.3-J, 6 tests ciblés | Récupération généralisée après crash simultané et utilisateurs réels absente |
| OS intégré | ADR-0001 et plan S0/S1 | Aucune ISO ArchiOS installable ni runtime WCE packagé |

**Ne pas convertir le nombre de tests en pourcentage global de compatibilité Windows.** Conserver les FAIL et les limites.

## 3. Travaux nécessaires, dans l'ordre

### W0 — Clore et borner R2.3-K
- Deux applications Wine indépendantes, deux cibles Linux et réponses tardives réelles ; vérifier séquences et hashes sans substitutions.
- Récupération des fichiers temporaires après panne sans supprimer un contenu encore utilisé.
- Rejouer alpha/beta, annulations, destructions, ZIP Unicode, caractères spéciaux, sélection multiple. Tout cas non qualifié doit être signalé comme limite et avoir une solution de repli explicite.
- Campagnes Mutter, KWin, wlroots et, séparément, souris/matériel physique. Exiger régressions R2.1–R2.3-J sans échec nouveau pour promouvoir un patch.
- Les patchs Wine restent sur `recherche` pendant cette qualification.

### W1 — Livraison minimale du WCE Controller (Rust)
- Manifeste de runtime versionné/digesté (Wine, DXVK, VKD3D), inventaire, choix de versions, contrôle de provenance, commande `wce doctor`.
- Profils par application, préfixes isolés, accès explicites aux documents, état persistant, journalisation structurée.
- Commandes initiales : `wce init`, `wce install <installer>`, `wce run <app>`, `wce list`, `wce remove <app>` ; implémenter progressivement avec tests.
- Aucune acquisition de DLL inconnue, aucun contournement des protections systèmes.

**Première tranche réalisée sur `main`** : le [contrôleur WCE](../../wce/controller/README.md) en Rust (sans dépendance externe) implémente `init`, `doctor`, `runtime import/verify/select/list/remove/manifest`, `install`, `run`, `list` et `remove`. Les manifestes de runtime (schéma 2, schéma 1 accepté) imposent provenance, licence, chemins relatifs contrôlés, empreintes SHA-256, modes et liens symboliques internes vérifiés à l'import et au diagnostic ; le générateur `runtime manifest` décrit un arbre local et déclare les dépendances système sans les copier. Les profils d'application utilisent des préfixes isolés, un état persistant et un journal JSONL. **W1.2** ajoute des verrous consultatifs OS par état, application et runtime (un `remove --purge` ou un `runtime remove` ne peut plus s'exécuter pendant qu'une application utilise le préfixe ou le runtime ; plusieurs `run` restent possibles), le contrôle des préfixes et la commande `recover` (nettoyage des staging abandonnés, marquage en échec des installations interrompues hors opérations actives, signalement des préfixes manquants/invalides/orphelins sans suppression inconnue), intégrée à `doctor`. 50 tests automatisés (34 unitaires, 16 d'intégration) passent sous Linux ; les scénarios lançant un faux Wine et les essais de concurrence multi-processus sont réservés à Unix. **W1.1** : la [preuve de laboratoire Wine 11.0 réel](W1.1-WINE-11.0.md) importe et vérifie un runtime de 1 430 fichiers et 12 liens symboliques (888 302 480 octets), puis installe et exerce 7-Zip 26.02 x64 (archive, extraction, SHA-256, relance, réinstallation, purge) dans un conteneur Debian trixie/Xvfb avec le runtime expérimental explicitement autorisé ; le journal est dans `docs/wce/evidence/`. Limites explicites : aucun runtime binaire versionné dans le dépôt (la CI utilise un faux Wine), pas encore d'image S1 ni de test Fedora Kinoite/KDE/matériel physique, pas de sandbox ni de restriction des accès aux documents, PE32/WoW64/MSI/.NET/DXVK/VKD3D non qualifiés, runtime de preuve construit sans Vulkan/OpenGL/audio/Wayland. Ces résultats valident le contrôleur et un scénario 7-Zip borné, pas la compatibilité Windows générale.

### W2 — Intégration Fedora/Plasma
- Packager Wine et WCE pour l'image x86-64, conserver `/home` et les préfixes sur les mises à jour.
- Associ­ations `.exe` et raccourcis, centre d'applications, interface Qt/QML WCE ; mode de repli non-XDND.
- Vérifier boot/install/update/rollback d'une image S1 dans une VM puis matériel physique séparément.

### W3 — Compatibilité Windows métier
- PE x64 et PE32/WoW64 ; EXE/MSI, installation/suppression, COM/OLE, .NET, WebView2 selon besoins mesurés.
- Matrice applications : installation, ouverture, opérations réelles, sauvegarde, impression, crash/reprise, données.
- Banc différentiel Windows/Wine sur les mêmes binaires et scénarios.

### W4 — GPU, média, sécurité, performance
- DXVK/VKD3D-Proton/WineD3D ; pilotes Vulkan réels, écran HiDPI, multi-écran.
- PipeWire, vidéo/codec, accès micro/caméra, permissions et portail.
- Sandbox/ACL/LSM, snapshot/rollback de préfixes à l'arrêt cohérent, contrôle de ressources, profilage CPU/GPU/RAM.
- Tests UEFI, Secure Boot, pilotes et stabilité sur matériel physique.

## 4. Critère du premier jalon utilisable : WCE Developer Preview

Une image ArchiOS x86-64 démarre en VM ; son bureau Plasma est fonctionnel ; une application Linux et **deux applications Windows représentatives** se lancent depuis le menu. Le contrôleur gère création de préfixes, lancement, désinstallation et traces d'erreur. Les fichiers, annulations et données persistent correctement entre redémarrages ; une mise à jour et un rollback système ne les effacent pas. Chaque cas possède un rapport PASS/FAIL et des empreintes de build.

**Non requis avant le premier aperçu :** compatibilité Windows universelle, ARM64, toutes fonctions XDND complexes, Windows GPU gaming complet. Ne pas laisser R2.3-K bloquer à lui seul S1.

## 5. Branche et méthode

- `main` : architecture, outillage testé et composants intégrables.
- `recherche` : correctifs Wine, investigations, résultats expérimentaux, cas négatifs.
- Tests de logique ≠ tests Wine réels ≠ qualification OS sur PC.
- Préserver intégrité, licences tiers (Wine LGPL etc.), versions exactes, provenance, hashes, conditions de test.

## Références

- [ADR-0001 — Architecture système](../architecture/ADR-0001-architecture-systeme.md)
- [R1-S — Synchronisation Win32](https://github.com/bozz33/ArchiOS/tree/recherche/recherche/R1-S)
- [R2.3-J — Reprise après annulation](https://github.com/bozz33/ArchiOS/tree/recherche/recherche/R2.3/J)
- [R2.3-K — Oracles et concurrence logique](https://github.com/bozz33/ArchiOS/tree/recherche/recherche/R2.3/K)
- [Plan de convergence OS/WCE](https://github.com/bozz33/ArchiOS/blob/recherche/recherche/PLAN_CONVERGENCE_ARCHIOS_2026-12-31.md)
