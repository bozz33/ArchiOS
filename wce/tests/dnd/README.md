# Contrôle d’un dépôt de fichiers WCE

Utiliser un répertoire de test vide et distinct des sources. Attendre la fin de chaque geste et l’arrêt des écritures. Le contrôle lit le répertoire sans le modifier. Il nécessite Python 3.9 ou ultérieur.

1. Calculer le SHA-256 de beta.txt avant le premier geste. Préparer alpha.txt avec un contenu différent.
2. Annuler le dépôt de alpha.txt et exécuter la première commande.
3. Déposer beta.txt et exécuter la seconde commande avec son empreinte de référence.

```sh
python check_transfer.py destination --empty
python check_transfer.py destination --copy beta.txt EMPREINTE_SHA256
python -B -m unittest discover -s .
```

Un code de sortie nul confirme l’état attendu à cet instant. Un refus peut laisser le dossier vide et doit rester comptabilisé comme transfert échoué. Le contrôle ne pilote aucune fenêtre, ne vérifie pas le protocole XDND et ne détecte pas une écriture transitoire déjà effacée. Les scripts et traces de qualification du moteur sont sur [recherche](https://github.com/bozz33/ArchiOS/tree/recherche/recherche/R2.3/H).

## Stabilité des fichiers

Le calcul utilise un descripteur ouvert et compare les identités et les métadonnées avant et après lecture. Sous Linux, le dossier est ouvert avec O_DIRECTORY et O_NOFOLLOW, le fichier est ouvert relativement à ce dossier avec O_NOFOLLOW et O_NONBLOCK. Sous Windows, les points de réanalyse sont rejetés et le contrôle utilise les chemins avec vérification d’identité. Les dossiers parents doivent rester fiables. Les contrôles détectent des substitutions observables et ne garantissent pas un instantané atomique face à des modifications concurrentes.

## Traces XDND normalisées

Exécuter `python protocol.py trace.json` pour le scénario d’exemple. Le résultat attendu est ["cancel", "copy"]. Chaque événement porte la génération croissante de son offre. La source de données indique indépendamment source_generation. Après position, status indique l’acceptation. request représente la première demande URI et data la disponibilité effective du contenu. release désigne le relâchement accepté par OLE. Pour un fichier virtuel, data doit le suivre. Une demande tardive après drop est permise. Le succès exige un contenu prêt et un retour finished positif. clear indique la libération de la sélection après chaque issue.

Ce profil de copie mono-source simplifie les positions répétées et les formats multiples. Le producteur de traces doit fournir la provenance réelle des données. Le validateur ne décode pas les paquets X11 et ne vérifie pas les octets reçus. Associer le résultat au contrôle SHA-256. Un refus explicite constitue une trace valide dont le résultat est refused.
