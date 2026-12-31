# ArchiOS — Plan de convergence système et WCE (31 décembre 2026)

**Nature :** décision de pilotage proposée, pas qualification matérielle ni engagement de compatibilité universelle.

## Objectif non négociable

Distribution Linux x86-64 utilisable comme OS principal, logiciels Linux natifs et logiciels Windows via WCE, **sans système Windows invité ni VM Windows en production**. Les VM restent autorisées pour le laboratoire. Ne pas réécrire Wine, le noyau ou les pilotes matériels par principe. Préserver les droits/licences des composants tiers.

## Constat du dépôt

- `main` (8d234e7) : documentation initiale, outils Python de validation XDND et CI Linux/Windows ; **aucune ISO installable**, aucun assemblage OS.
- `recherche` (R0–R2.3-K) : études système, R1-S, qualification 7-Zip et patchs Wine expérimentaux ; les preuves sont circonscrites aux configurations testées.
- La séquence R2.3 consacrée à XDND/OLE a produit des gains réels, mais ne couvre pas tout WCE ni l'expérience quotidienne d'un OS.

## Décision de pilotage : deux chantiers parallèles avec limites strictes

### Axe A — WCE : clôture bornée du glisser-déposer R2.3-K

Critères de sortie :
1. Deux sources Wine et deux cibles dans un banc réel ; séquences croisées et annulations observables, sans substitution de contenu ni dépôt fantôme.
2. Après annulation, copie suivante correcte sans temporisation artificielle ; `alpha` et `beta` possèdent noms et SHA-256 distincts.
3. Nettoyage sous superviseur : isolation par session et offre, ressources encore utilisées préservées, récupération après incident prouvée, contenu inconnu conservé plutôt que supprimé.
4. Membre ZIP Unicode, chemins réservés et multi-sélection : soit PASS avec preuves, soit limites explicitement documentées et gelées.
5. Comparaison Mutter / KWin / environnement wlroots ; matériel Linux physique restant un jalon séparé.
6. Régression R2.1–R2.3-J rejouée ; vérification des licences et provenance des patchs avant promotion.

**Règle :** éviter l'expansion indéfinie des variantes XDND. Si un cas n'est pas qualifié, le laisser expérimental et utiliser un chemin d'extraction/copie explicite pour les premières images système.

### Axe B — ArchiOS système : démarrage immédiat en parallèle

#### S0 — Décision du socle
- Évaluer les bases R0.7 (Fedora Kinoite, openKylin ou autre candidat motivé) selon documentation de build, support matériel, mises à jour transactionnelles, packaging Wine, politique de sécurité et maintenabilité.
- Choisir une **base provisoire de laboratoire**, sans la présenter comme décision définitive de distribution.

**Sortie :** décision versionnée + matrice d'arbitrage + commandes reproductibles.

#### S1 — Première image démarrable
- Créer une image Linux x86-64 non modifiée au départ, avec démarrage UEFI en VM, bureau, terminal, réseau, audio, gestionnaire de fichiers et installer/réparation documentés.
- Vérifier installation, redémarrage, mise à jour et retour arrière ; ne pas confondre réussite en VM et matériel réel.

**Sortie :** image avec provenance, empreinte SHA-256, journal de build, scénario VM PASS/FAIL.

#### S2 — WCE utilisable
- Installer Wine/WoW64 à partir de composants sous licence compatible, puis intégrer uniquement des patchs qualifiés.
- Outils de création et gestion de préfixes, associations de fichiers, isolation, journaux et désinstallation.
- Installer et exercer plusieurs logiciels Windows représentatifs (7-Zip, application GUI, installation MSI, .NET/COM selon besoins réels).

**Sortie :** matrice de scénarios métier, pas seulement lancement de processus.

#### S3 — GPU, compatibilité et sécurité
- DXVK/VKD3D-Proton et solutions alternatives selon matériel ; tests Vulkan/DirectX sous VM puis GPU physique.
- Permissions d'accès aux fichiers et périphériques, sandbox, mises à jour sécurisées, rollback, SBOM/licences.
- Tests négatifs : crash, annulation, coupure, espace disque et corruption volontaire.

#### S4 — Matériel réel et première version développeur
- Boot UEFI et installation sur une machine Linux x86-64 physique ; Wi-Fi/Ethernet, graphique, son, USB, veille, mises à jour et rollback.
- Publication seulement après recette de sécurité et intégrité, clairement labellisée préversion.

## Organisation Git

- `recherche` : matrices de choix, benchmarks, prototypes Wine, résultats, cas négatifs, rapports de qualification.
- `main` : noyau de produit et outillage qualifié ; préférer des PR avec scénarios d'acceptation.
- Ne pas importer le fork Wine entier dans ArchiOS ni mélanger les DLL/so de versions distinctes.
- Stocker une référence exacte des versions, des patchs et des empreintes de builds.

## Prochaines actions immédiates

1. Geler le périmètre R2.3-K et instrumenter deux gestes concurrents **réels** (les 25 tests Python restent des oracles, pas une preuve Wine).
2. Écrire une grille de sélection de base Linux S0, consulter les artefacts R0.7, puis décider du socle provisoire.
3. Construire une image S1 démarrable et la tester en VM en parallèle de K2 ; réserver la machine physique pour une qualification distincte.
4. Livrer une première WCE utilisable même si XDND virtuel multi-cible reste optionnel.

## Indicateurs de projet (faits, non pourcentages fictifs)

- Tests : nom du scénario, version exacte, machine, noyau/compositeur, état PASS/FAIL, preuve vérifiable.
- Compatibilité : installation, fonctionnement, intégrité, annulation, crash, reprise et performance.
- Système : démarrage, mise à jour, rollback, matériel, sécurité et expérience utilisateur.
- Aucun taux global de « compatibilité Windows » ni pourcentage d'« OS terminé » sans dénominateur et méthode.

## Liens internes

- [Registre et plan de recherche R0–R3](../README.md)
- [R0.7 — Socle Linux](../R0.7/WCE_Recherche_R0.7_Socle_Linux_Securite_Mises_a_jour_2026-12-28.md)
- [R1-S — Comparaisons Win32](../R1-S/README.md)
- [R2.3 — Prototypes XDND](../R2.3/README.md)
- [R2.3-K — Oracles](../R2.3/K/README.md)
