# ArchiOS — Décision de conservation openKylin et politique de mises à jour proposée

Date : 2 janvier 2027. Statut : intention de conception à qualifier, et non preuve d'implémentation.

## Décision du projet

Même si Fedora Kinoite reste le socle privilégié pour le prototype ArchiOS S1, **ne pas abandonner les recherches sur openKylin**. Conserver explicitement trois pistes :
1. **KWRE** — intégration des applications Windows, gestion des EXE/MSI et expérience utilisateur.
2. **Panshi** — comparer le modèle de déploiement et de mise à jour avec OSTree/rpm-ostree, y compris rollback et sécurité.
3. **UKUI** — observer les fonctionnalités et les conventions d'expérience utilisateur qui pourraient inspirer le bureau ArchiOS, sans copier des ressources propriétaires ou des éléments de marque.

La réutilisation de code est subordonnée à l'audit du code source, des licences, de la compatibilité, de la sécurité et des conditions de redistribution. Cette veille ne constitue pas un changement de base du prototype.

## Politique de maintenance Linux recommandée

Le noyau et les paquets amont continuent d'être maintenus par leurs communautés et Fedora dans la fenêtre de support applicable. **L'équipe ArchiOS devient responsable de la sélection, de l'assemblage, des vérifications, de la diffusion, de la signature, des migrations et du support de ses propres images dérivées.** Ne pas confondre « Fedora publie un correctif » et « une image ArchiOS effectivement mise à jour est disponible ».

### Trois cadences indépendantes
- **OS :** images signées et versionnées (noyau, paquets, KDE, pilotes), déploiement atomique OSTree/rpm-ostree, rétention d'une version de repli, snapshots/sauvegardes des données hors OS si migrations.
- **WCE :** Wine, DXVK, VKD3D, modules d'intégration et profiles runtime versionnés, qualifications applicatives et rollback propres.
- **Applications/données :** fichiers utilisateurs, préfixes, préférences, programmes installés ; migrations compatibles ou restaurables et protection contre perte lors des mises à jour.

### Pipeline avant diffusion
1. Surveiller les avis de sécurité Fedora/Linux/KDE/Wine et les nouvelles versions amont.
2. Vérifier provenance, licences et signatures puis composer une image ArchiOS reproductible.
3. Tests unitaires/CI, boot UEFI, mise à jour/rollback, applications Linux/Windows, pilotes et confinement.
4. Publier vers canaux canary -> beta -> stable avec images signées et notes de changements.
5. Contrôler incidents, arrêter une diffusion défaillante, proposer une version antérieure sûre. Les mises à jour de sécurité urgentes exigent un processus accéléré, mais jamais un contournement silencieux de la validation.
6. Planifier le rebase Fedora avant fin de support (cycle Fedora ~13 mois), et tester les transitions de version.

### Tests bloquants restants
- S0-06 vrai update rpm-ostree, S0-07 rollback, S0-08 persistance sur /home et préfixes après update/rollback.
- S0-10 permissions/sandbox, signatures et canal de distribution.
- Distinguer clairement mises à jour du déploiement système, des runtimes et des données. Un rollback OSTree ne restaure pas automatiquement les documents ou tous les changements dans /var.

Documentation : https://coreos.github.io/rpm-ostree/administrator-handbook/ ; https://fedoraproject.org/wiki/Fedora_Release_Life_Cycle ; https://github.com/bozz33/ArchiOS/blob/main/docs/architecture/ADR-0001-architecture-systeme.md

**Aucune mise à jour automatique ArchiOS ni pipeline de publication n'est implémenté par ce document.**
