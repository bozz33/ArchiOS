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
