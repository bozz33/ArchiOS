# ArchiOS — R0.1 et R0.2 : synthèse historique reconstituée

**Archivage : 28 décembre 2026.** Les rapports originaux de ces deux phases n'ont pas été retrouvés parmi les livrables disponibles. Ce document restitue les orientations et conclusions des échanges antérieurs, en les distinguant des rapports originaux R0 et R0.3–R0.5. Il n'est ni un procès-verbal contemporain des deux phases ni une preuve d'exécution.

## R0.1 — Périmètre et architecture de départ

- Objectif : concevoir un système d'exploitation Linux capable de prendre en charge le plus grand nombre possible d'applications Windows, dans une expérience intégrée au bureau natif. La compatibilité maximale est un objectif de R&D, et non une garantie de 100 %.
- Contrainte fondamentale : pas d'installation de Windows invité, pas de VM nécessaire pour faire fonctionner les applications chez l'utilisateur. Un Windows légal sur machine physique de référence peut être utilisé uniquement au laboratoire différentiel.
- Wine constitue le socle candidat d'implémentation Win32/NT en mode utilisateur. ReactOS sert de référence de concepts et de tests, non de noyau à fusionner avec Linux. Winux a été étudié en tant que distribution orientée vers une expérience Windows ; ne pas confondre apparence du bureau et conformité aux interfaces Windows.
- WCE (Windows Compatibility Engine) désigne le moteur interne d'ArchiOS : lancement, profils isolés, dépendances, intégration du bureau, diagnostics et qualification. Ne pas confondre avec JarvisOS.
- Commencer en x86-64, inclure les applications 32 bits via WoW64, puis traiter les autres architectures séparément. Les pilotes Windows noyau, DRM et anti-triche non compatibles restent des limites explicites, non des protections à contourner.

## R0.2 — Approfondissement des candidats

| Projet/technologie | Fonction à évaluer pour ArchiOS | Position de recherche |
|---|---|---|
| openKylin | Distribution Linux candidate, expérience de bureau, intégration et compatibilité applicative | Candidat initial, pas une base définitivement choisie ; vérifier le code, les licences, l'indépendance de maintenance, la compatibilité matérielle, mises à jour et rollback |
| Wine, WoW64 | Chargement des PE, appels Win32, ABI 32/64 bits | Priorité d'investigation et de qualification ; stabiliser une version épinglée |
| Linux NTSYNC | Primitives de synchronisation NT | Mécanisme ciblé, pas un noyau NT ; vérifier la présence du pilote, les droits et le repli WineServer |
| DXVK, VKD3D-Proton | Traduction Direct3D vers Vulkan | Briques candidates conditionnées par GPU, pilote, version et fonctionnalités réelles |
| Proton | Référence d'intégration jeux et correctifs Wine | Étudier les composants et leurs tests ; ne pas présumer la compatibilité des applications professionnelles |
| ReactOS | Référence indépendante de l'organisation NT et des tests | Étude comparative, pas remplacement de Linux et pas transplantation sans justification/licences |
| Winux | Distribution et ergonomie Windows-like | Inspiration fonctionnelle et documentaire seulement ; pas de copie de l'interface propriétaire Windows |
| WinBoat et approches Windows/KVM | Exécution au moyen d'un Windows invité | Non admissibles comme moteur de production au regard de la contrainte sans VM |

Les échanges antérieurs évoquaient un système atomique/immuable ; la décision sur la distribution, le système de fichiers, le modèle d'image et le noyau reste à prendre après évaluation. Les références Wine de recherche ne sont pas des versions validées pour production. R0.3–R0.6 poursuivent l'audit code et les sondes ciblées.

## Sources pour poursuivre et vérifier

- [WineHQ](https://www.winehq.org/) ; [Wine 11.0](https://www.winehq.org/news/2026011301)
- [Linux NTSYNC](https://docs.kernel.org/userspace-api/ntsync.html)
- [ReactOS](https://reactos.org/) ; [dépôt ReactOS](https://github.com/reactos/reactos)
- [openKylin](https://www.openkylin.top/) 
- [DXVK](https://github.com/doitsujin/dxvk) ; [VKD3D-Proton](https://github.com/HansKristian-Work/vkd3d-proton)
- [Proton](https://github.com/ValveSoftware/Proton) ; [WinBoat](https://github.com/winboat-org/winboat)

Ces liens sont des points de reprise de l'étude. Les résultats matériels et applicatifs réels de R0.1/R0.2 ne sont pas disponibles. Pour les preuves statiques et expériences limitées, voir les phases suivantes.
