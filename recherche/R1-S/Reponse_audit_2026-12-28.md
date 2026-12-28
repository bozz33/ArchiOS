# Réponse à l'audit externe de e030fb5 et transition vers R1-S

Audit reçu le 28 décembre 2026. Il porte sur R0–R0.6 (commit e030fb5), alors que R0.7 a depuis été publié (661083b). Les chemins absolus de l'environnement personnel de l'auditeur ne sont pas archivés. Les rapports originaux et leurs empreintes restent intacts.

| Constat / action | Traitement |
|---|---|
| Aucun vrai résultat différentiel | Priorité R1-S : 84 assertions Win32, comparateur strict et 3 répétitions sur VM; workflow et protocoles. Campagne 001 terminée : [252/252 comparaisons réelles en VM](evidence/2026-12-28-run-52287835583/README.md). |
| CRLF/LF et empreintes | .gitattributes EOL LF, exclusions binaires, pas de réécriture/renormalisation historique. |
| Licence | Décision utilisateur : choisir une licence recommandée; Apache-2.0 pour contributions originales, NOTICE tiers; ne change pas les licences amont. Inventaire détaillé et compatibilité de redistribution à établir avant build OS. |
| CI manquante | Workflow tests historiques, prototypes nouveaux, compilation PE et comparaison VM. Les actions sont épinglées à des SHA vérifiés. Exécution réelle confirmée par le run 52287835583. |
| Main vide | Lien vers la recherche, LICENSE, NOTICE et règles Git ajoutés à main (commit dc41e2e). Aucun code de recherche/OS sur main. |
| Dérive numérotation | La convention du registre actuel remplace uniquement le plan historique; R0.x études, R1.x qualification des interfaces, R2 applications réelles, R3 correctifs upstream et image intégrée. Plan du 3 décembre conservé comme archive. R1-S lancé en parallèle de R0.8/R0.9. |
| Manifeste MSIX Executable et annuaire ZIP trop tardif | Version v2 séparée : 27/27 tests locaux sur fixtures. DTD/ENTITY conservateur, pas de signature ou PE/CLR; MVP Rust ultérieur. |
| Sonde Win32 erreurs et métadonnées | R1-S C versionnée journalise erreurs/valeurs et runtime, runner journalise empreinte/mode/version/répétition. Original R0 gardé comme preuve historique; tests fichier partage et MAX_PATH à réviser dans une suite R1-F distincte. |
| Comparaison aveugle des champs variables, NaN/Infinity | R1-S : schéma et contrat strict, séparation métrique/état, refus double-échec et données incohérentes; 19 tests. Les tolérances de temps seront définies et gelées après campagne de calibration, pas déduites de valeurs arbitraires. |
| Inventaire R0 épinglé anciens commits | Ne pas changer les révisions historiques. Chaque nouvelle étude a son inventaire versionné; R0.8 utilisera tags/commits, SHA et inventaire permanent. |
| R0.6 os.environ global | Limite d'intégration du script historique; exécuter en processus autonome; refactor v2 si usage module, pas modifier la preuve publiée. |
| Cosmétique exemples / CSV | Exemples et CSV d'origine conservés; ne pas modifier les artefacts historiques uniquement pour esthétique. |
| Premier MVP Rust et PE/CLR | Non démarré ni compilé ici; priorité aux preuves différentielles, ensuite design et qualification du parser Rust avec crates auditées. |

**Décision utilisateur actualisée :** autoriser les machines virtuelles pour la R&D/qualification. Ne pas confondre VM de laboratoire (Windows de référence et Linux/Wine), utilisable pour de vraies mesures API en environnement virtualisé, avec une VM exigée à l'exécution d'ArchiOS en production. Les preuves physiques restent distinctes. Le présent environnement Linux n'a ni Wine, ni compilateur MinGW, ni /dev/kvm détectés. Aucun achat/hébergement ou VM privée n'a été provisionné; GitHub Actions standard est le premier banc proposé.
