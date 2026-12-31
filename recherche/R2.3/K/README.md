# ArchiOS — R2.3-K : oracle de cycle de vie XDND (travaux préparatoires)

## Objectif
Préparer la qualification des **offres concurrentes**, des annulations et du nettoyage des fichiers temporaires, sans modifier les correctifs Wine déjà qualifiés en R2.3-J.

Ce premier lot est un **modèle de référence Python** ; il n'injecte aucun événement X11/Wayland, ne lance pas Wine, ne teste pas les courses réelles de threads et ne supprime aucun fichier. Il ne constitue ni une correction du pilote, ni une preuve de compatibilité multi-compositeur.

## Fichiers
- `offer_model.py` : registre d'offres à générations indépendantes, transitions explicites, liaison d'identité du contenu, compteur de lecteurs et refus de récupération prématurée.
- `test_offer_model.py` : 12 tests unitaires sur les invariants du modèle.

Depuis ce répertoire, avec Python 3.10 ou ultérieur :

```sh
python -B -m unittest discover -s . -p 'test_offer_model.py' -v
```

Les 12 tests ont réussi dans un environnement Python local de développement avant publication. Ils **ne** doivent **pas** être comptés comme nouveaux tests Wine/XWayland ni comme résultats de laboratoire R2.3-K.

## Invariants
1. Chaque nouveau geste obtient une génération différente ; les données de A ne sont jamais réutilisées dans B.
2. La publication d'un contenu est à usage unique par génération.
3. Aucun dépôt sans contenu publié correspondant à l'identité de l'offre.
4. Une offre annulée ne peut être déposée ou republiée.
5. Le signal de fin XDND ne prouve **pas** que la cible a terminé de lire le contenu.
6. Une récupération n'est autorisée qu'après état terminal, absence de lecteurs et preuve externe que la source est arrêtée **et** que la cible a libéré ses données.
7. Les erreurs et doubles clôtures sont rejetées plutôt que corrigées silencieusement.

Le modèle utilise une chaîne `content_id` arbitraire : le banc réel devra la relier à des identifiants de fichier, des empreintes et une génération de sélection observée. Les drapeaux `source_dead` et `target_released` sont des **preuves externes à établir**, et non des valeurs à déduire d'un simple timeout.

## Programme des essais réels R2.3-K
- Instrumenter deux sources 7-Zip indépendantes et deux cibles ; croiser les sélections et annulations rapides.
- Rejouer alpha/beta avec interruption de source et réception tardive de `SelectionNotify`.
- Vérifier que les journaux conservent les identités des gestes, des répertoires et des données.
- Ajouter un protocole de récupération durable et des tests de liens symboliques/hardlinks avant tout effacement réel.
- Étendre aux membres ZIP Unicode, caractères réservés, sélection multiple, KWin et wlroots.
- Rejouer les régressions R2.1–R2.3-J avant toute promotion sur `main`.

## État
**R2.3-K / préparation : oracle testé ; aucune qualification graphique nouvelle ; patchs Wine 0015/0016 inchangés.**

Références : [rapport J](../J/README.md), [tests de contrôle sur main](../../../../wce/tests/dnd/README.md).

## Extension K1 — Garde des réponses tardives (31 décembre 2026)

- `selection_gate.py` : modèle séparé de l'unicité du propriétaire XDND par affichage et d'une génération de propriété (`epoch`) qui augmente à chaque remplacement ou invalidation.
- `test_selection_gate.py` : **13 tests additionnels**, dont six permutations exhaustives de l'ordre de livraison de trois réponses asynchrones (deux anciennes et une nouvelle).
- **25 tests de référence réussis localement** : 12 tests du premier oracle et 13 tests additionnels.

Exécution :

```sh
python -B -m unittest discover -s . -p 'test_*.py' -v
```

**Invariants supplémentaires** : aucune lecture de contenu pendant le survol ; une réponse n'est acceptée qu'une seule fois et uniquement si son jeton appartient à l'offre/génération/époque courante ; l'annulation ou le remplacement invalide les requêtes en attente ; les deux affichages restent isolés ; les réponses de contenu déjà sollicitées peuvent être validées après l'état FINISHED tant que la sélection n'a pas été libérée (modèle, pas garantie générale de X11).

**Limites critiques :** Ce sont des tests déterministes de logique, sans threads physiques, sans interleavings noyau, sans trafic X11 réel, sans Wine et sans validation Mutter/KWin/wlroots. Le `content_id` est un identifiant symbolique, pas une preuve cryptographique. Le contrôleur du vrai pilote devra définir des propriétés de synchronisation explicites, les règles de possession par écran X11, les références sur `IDataObject` et la gestion des réponses réellement asynchrones. Aucune promotion dans `main` ni modification Wine n'est impliquée.
