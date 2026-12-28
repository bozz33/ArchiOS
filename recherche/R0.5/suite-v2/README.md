# R0.5 — durcissement v2 du prototype de précontrôle

Cette version **distincte** conserve le rapport, les résultats et le script R0.5 d'origine. Elle répond à l'audit de e030fb5 : valider aussi les attributs Executable du manifeste, et borner la taille de l'annuaire central ZIP avant l'instanciation de ZipFile. Les chemins relatifs Windows acceptent séparateurs "/" ou "\\"; refus de racine, "..", ".", drive, chemin réseau, composant vide, caractères réservés/ADS et noms de périphériques DOS listés. Aucune extraction. Le prototype rejette ZIP64, multi-disque, trailing data/non-conformités d'EOCD, archives au-delà des limites et compte déclaré divergent. Le précontrôle lit et analyse le ZIP sur le même descripteur. Ce n'est pas un validateur MSIX de production (pas de validation de signature, de schema, de conformité entière des noms Windows, de collision sur l'ensemble Unicode/normalisation, de vérification PE/CLR ou de sécurité générale contre tous les ZIP malformés). Il faut un fichier stable de provenance contrôlée. Le filtre DTD/ENTITY reste conservateur et peut refuser du texte sans danger. Les erreurs de qualification sont fail-closed.

```bash
python3 preflight_v2.py --self-test
```

27/27 tests synthétiques réussis, contre 20 tests de l'original ([journal](validation.txt)); 7 cas supplémentaires, dont 8 sous-cas de chemins dangereux, chemin relatif valide, comptage EOCD, taille de central directory, ZIP64 et données finales. La lecture PE/CLR et le MVP Rust seront une phase séparée, testée sur fixtures et binaires légitimes; aucun Rust compilé ici. Les résultats sont purement métadonnées, jamais autorisation d'installation.
