# ArchiOS — dossier de recherche WCE

**État au 28 décembre 2026.** ArchiOS est un projet de système d'exploitation Linux compatible avec les applications Windows. WCE (Windows Compatibility Engine) est son moteur de compatibilité envisagé. Ce dépôt de recherche n'est pas encore une distribution installable.

## Objectif et contraintes

- Exécuter les applications Windows sans Windows invité ni machine virtuelle requise chez l'utilisateur. Les VM sont autorisées pour le laboratoire par décision du 28 décembre 2026 (pas en tant que moteur Windows invité de production).
- Conserver Linux comme noyau et ses pilotes matériels natifs.
- Cibler d'abord x86-64, avec WoW64 pour les logiciels Windows 32 bits.
- Réutiliser les briques mûres (Wine, DXVK, VKD3D-Proton et composants Linux) et étudier les manques avant d'implémenter de nouveaux composants. Rust est proposé pour le plan de contrôle, non pour réécrire systématiquement toutes les couches existantes.
- Qualifier un comportement, pas simplement le lancement ; ne pas promettre une compatibilité universelle sans preuve. Respecter licences, droits, intégrité des protections et isolation.

## Registre des phases

| Phase | Contenu | Niveau de preuve / état |
|---|---|---|
| [R0](R0/README.md) | [Étude Windows/Wine/ReactOS](R0/docs/Etude_Windows_Wine_ReactOS_2026-12-03.md), [rapport initial](R0/docs/R0_rapport.md), [matrice](R0/docs/matrice_r0.csv), protocole PE, outils de comparaison | Archives originales du 3 décembre ; exemples synthétiques, exécution PE à faire |
| [R0.1–R0.2](R0.1-R0.2/Synthese_historique.md) | Contraintes, choix techniques et comparaisons de candidats | Synthèse reconstituée, originaux indisponibles |
| [R0.3](R0.3/WCE_Audit_Source_R0.3_2026-12-28.md) | WineServer, NTSYNC, WoW64, ReactOS, tests du noyau | 21 lectures, 8 assertions de présence statique |
| [R0.4](R0.4/WCE_Recherche_R0.4_Architecture_NT_2026-12-28.md) | ABI NT, PE, mémoire, objets, sécurité, pilotes ; [sonde C](R0.4/WCE_R0.4_abi_probe.c) | 26 lectures, 10/10 observations ABI en ELF natif, pas d'exécution PE |
| [R0.5](R0.5/WCE_Recherche_R0.5_Ecosysteme_Applicatif_2026-12-28.md) | COM/OLE, MSI/MSIX, .NET, WinRT, WebView2, ADO ; [précontrôle Python](R0.5/WCE_R0.5_preflight.py) | 56 lectures réussies sur 61 tentatives, 20 tests synthétiques |
| [R0.6](R0.6/WCE_Recherche_R0.6_Graphismes_GPU_Multimedia_2026-12-28.md) | DirectX, graphismes, GPU, multimédia, bureau, compute ; [sonde](R0.6/WCE_R0.6_native_probe.py), [mesures](R0.6/native_probe_results.json), [inventaire reconstitué](R0.6/source_inventory_reconstitue.json), [delta DXVK](R0.6/dxvk_required_features_delta.json) | 88/101 lectures comptabilisées initialement ; 61/63 relectures documentées à l'archivage ; 3 essais natifs réussis et 2 bloqués ; qualification Windows et GPU physique ouverte |
| [R0.7](R0.7/WCE_Recherche_R0.7_Socle_Linux_Securite_Mises_a_jour_2026-12-28.md) | Distribution, noyau, matériel, intégrité, boot, sandbox, mises à jour ; [sonde native](R0.7/WCE_R0.7_native_probe.c), [mesures](R0.7/native_probe_results.json), [inventaire de sources](R0.7/source_inventory.json), [modèle d'update](R0.7/WCE_R0.7_update_model.py), [journal](R0.7/update_model_validation.txt) | 41/45 lectures, 21 groupes de recherche statique, 2 essais natifs réussis et 2 observations bloquées, 27/27 tests de politique synthétiques |

Les archives R0 et R0.3–R0.5 ont été importées sans modification des originaux. R0.1–R0.2 sont des synthèses historiques, non des originaux. R0.6 est le rapport de recherche graphismes ; son journal détaillé initial de lectures n'a pas été conservé et le registre reconstitué est explicitement distinct. R0.7 documente le comparatif et la qualification à venir de la base Linux ; ses preuves n'établissent pas un déploiement physique. Les références de tiers sont des sources d'étude ; aucun choix de version de production n'est implicitement ratifié.

## Qualification R1 ouverte en parallèle des recherches

[R1-S : banc de synchronisation Win32](R1-S/README.md) — 84 assertions dans S01–S11, sonde PE compilée, comparateur strict (19 tests synthétiques), [première campagne VM](R1-S/evidence/2026-12-28-run-52287835583/README.md) : 252/252 comparaisons sur Windows Server 2025 vs Wine 9.0, S12 NTSYNC séparé/non qualifié. [Réponse à l’audit](R1-S/Reponse_audit_2026-12-28.md). [Précontrôle MSIX R0.5 v2](R0.5/suite-v2/README.md) — 27 tests synthétiques. Les originaux ne sont pas modifiés. Les campagnes VM sont autorisées, mais la recette matérielle réelle (GPU, firmware, boot, etc.) reste distincte.

Apache-2.0 s’applique aux contributions originales du projet, pas aux composants tiers cités. Voir [LICENSE](../LICENSE) et [NOTICE](../NOTICE).

## Niveaux de preuve

1. Documentation et obligations d'API (contrats annoncés).
2. Audit code source avec tag/commit, chemin, lignes et empreinte disponibles (preuve statique).
3. Tests de prototypes locaux et données synthétiques (preuve circonscrite).
4. Comparaison différentielle réelle sur Windows de référence et Linux/Wine, même binaire PE, environnement/version gelés. Distinguer résultats en VM (laboratoire autorisé) et résultats sur matériel physique.
5. Recettes d'applications réelles, versions, opérations métier, matériel, régressions et sécurité.

Le niveau 4 est amorcé par R1-S en VM (périmètre 84 assertions sur 11 familles); la qualification physique, le chemin NTSYNC, Wine 11.x et le niveau 5 restent à réaliser et documenter. Les mesures de niveaux 1–3 ne constituent pas une preuve de compatibilité de toutes les applications ni un taux de couverture de Windows.

## Feuille de route

- R0.7 : recherche documentaire et prototypes terminés ; openKylin 3.0 SP1 et Fedora Kinoite 45 à qualifier physiquement (aucun choix définitif).
- R0.8 : analyser projets complémentaires et stratégie amont/maintenance/licences.
- R0.9 : consolider architecture, modules indépendants, critères d'acceptation et décisions à ratifier.
- R1 : prototypage et qualification différentielle des interfaces Win32/NT, packages, graphismes et multimédia ; R1-S ouvert en parallèle de R0.8/R0.9, comparaison VM puis campagne matérielle distincte.
- R2 : installer et éprouver des versions précises d’applications réelles sur des scénarios de bout en bout, mesurer fiabilité et performances.
- R3 : correctifs amont prouvés par divergences, intégration système et corrections de régression. Cette numérotation actualise le plan historique du 3 décembre, conservé sans réécriture.

## Reproduction et archivage

Chaque phase contient son rapport, ses scripts disponibles et ses limites. Pour les vérifications d'import : [journal](verification_import_2026-12-28.txt). Consulter les instructions R0 avant tout test Windows. Aucun exécutable Windows, artefact binaire de tiers, clé, licence propriétaire ou donnée métier n'est ajouté à ce dossier.

La branche `recherche` accueille les recherches, décisions motivées, sources, sondes et résultats. Toute future étude doit distinguer hypothèse, observation statique, mesure réelle, blocage et décision proposée. Conserver les rapports antérieurs et ajouter les nouvelles versions sans réécrire l'historique.
