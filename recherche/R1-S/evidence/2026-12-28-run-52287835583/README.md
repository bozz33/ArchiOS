# R1-S — campagne VM 001 : résultat réel

Date : 28 décembre 2026. [GitHub Actions, run 52287835583](https://github.com/bozz33/ArchiOS/actions/runs/52287835583), source d820c8c28ab539d57b768f5c79adae9e082b4f8c. Les quatre jobs **build, windows, wine, compare** ont conclu success. Les artefacts des deux VM et du comparateur ont été récupérés, leurs SHA-256 ZIP vérifiés, puis les sorties brutes reparsées et comparées indépendamment dans notre environnement Python. Le résultat recalculé est identique au fichier compare.json de la CI. Les trois répétitions de chaque VM ont exactement 84 observations, toutes PASS et sans erreur de processus.

| Banc | Système et version réels | Résultat |
|---|---|---|
| Windows | Windows Server 2025, 10.0.26100, AMD64, VM GitHub | 252/252 assertions PASS |
| Wine | Ubuntu runner, Linux 7.0.0-1020-azure x86_64, wine-9.0 (Ubuntu 9.0~repack-4build3) | 252/252 assertions PASS |
| Comparaison | Même binaire PE x64 c474380408daf24ee116143e49d96dec7aa92b12a793622e708d0709d4a6b4e7 | 252/252 MATCH_PASS, 0 écart, 0 absence |

Le hash du ZIP et des binaires a aussi été vérifié à partir de l'artefact PE. Compilateur x86_64-w64-mingw32-gcc (GCC) 13-win32; PE format pei-x86-64. L'ancien win32_probe_r0.exe a **été compilé seulement**, n'a pas été exécuté par ce workflow. Les trois répétitions sur les deux VM représentent 504 observations d'exécution et 252 comparaisons de mêmes cas.

Les preuves brutes [Windows](windows/report.json) et [Wine](wine/report.json) contiennent chacune rapports JSON et trois fichiers JSONL; six stderr sont réellement vides. [Comparatif](comparison/compare.json), [manifeste d'archivage](manifest.json), [SHA256SUMS](SHA256SUMS), [toolchain](toolchain.txt). Les fichiers issus de l'artefact sont stockés octet pour octet; la configuration Git exempte les preuves brutes de normalisation EOL. Le manifeste liste tailles et SHA de tous ces fichiers (il ne s'auto-hache pas). Les binaires de la CI ne sont pas incorporés à Git; l'artefact PE est retenu 7 jours. Si l'artefact expire, reconstruire et lancer **une nouvelle campagne** en vérifiant le SHA de ce nouveau binaire, pas prétendre qu'il est identique. L'empreinte du premier build demeure archivée.

Les mesures de temporisation brutes (ms) sont distinctes des résultats fonctionnels : timer relatif Windows 93/109/94, Wine 101/100/101; absolu Windows 516/500/516, Wine 500/500/500; stress jointure Windows 16/16/0, Wine 18/18/17. Ces différents compteurs n'établissent ni benchmark ni supériorité de l'un ou l'autre. Pas de seuil de performance calibré.

**Périmètre démontré :** première preuve fonctionnelle différentielle réelle en VM, Win32 x64 S01–S11, sur les versions ci-dessus. Wine est **9.0**, non 11.x. /dev/ntsync non visible dans la VM Wine; backend NTSYNC non prouvé, même si le noyau annonce 7.0. S12 non qualifié. GPU, pilotes, Secure Boot, exécution PE32, MSI/MSIX réels, applications métier, endurance, sécurité et qualification de la future distribution ArchiOS non attestés. Aucune VM Windows n'est prévue dans le produit final. La prochaine campagne doit répéter la même suite avec Wine 11.x épinglé, puis qualifier séparément les chemins NTSYNC avec/sans support dans des VM que nous contrôlons.
