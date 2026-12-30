# R2.3-C — Copies de 7-Zip vers Linux

**Qualification X11 partielle.** Sur Wine 11.0 et Wine 12.0-rc3, les copies physiques vers PCManFM et Xfe fonctionnent dans les scénarios ci-dessous. Pour les archives, seule la copie vers Xfe avec validation au clavier est démontrée. Le transfert sortant reste expérimental.

## Ce que mesurent les deux séries

Chaque moteur a exécuté une série avec xtrace sur PCManFM et Xfe, puis une autre avec xtrace sur PCManFM seul. Les mêmes modules c1d sont chargés. Les gestes sont pilotés sur Xvfb et Openbox. Une deuxième fenêtre 7zFM occupe la zone derrière la cible Linux.

| Geste | Résultat cumulé des deux moteurs |
|---|---|
| Fichier physique vers PCManFM, nom simple | 4 copies sur 4 |
| Fichier physique vers PCManFM, Étude 東京 #% &.txt | 4 copies sur 4 |
| Fichier physique vers Xfe, Copy here au clavier | 8 copies sur 8 |
| Membre de ZIP vers Xfe, Copy here au clavier | 8 copies sur 8 |
| Échap pendant le survol de PCManFM ou Xfe | 8 annulations sur 8, aucun dépôt et sélection relâchée |
| Membre de ZIP vers PCManFM | 4 refus sur 4 avant dépôt |
| Menu Xfe au clic automatisé, première série | 4 refus physiques et 2 refus virtuels, à investiguer |

Les 24 copies réussies sont contrôlées par SHA-256. Les essais au clic ne sont pas compris dans ce chiffre. Les essais préparatoires sous c1a, c1c et c1d sans suffixe ne sont pas agrégés. Le premier geste Unicode de la série tracée ouvrait la commande Copier par F5 sans démarrer un glisser. Il a été rejoué après actualisation par Ctrl+R. Les refus Xfe au clic restent inexpliqués. Le protocole avait bien fourni les URI, puis Xfe a répondu par un refus. Un essai préparatoire a aussi produit un BadWindow côté Xfe. La stabilité du parcours souris n'est pas établie.

Le fichier physique contient 13 octets, le membre homonyme dans le ZIP 21 et le fichier entrant 26. Le contrôle vérifie le contenu reçu avant renommage, le maintien des sources et l'absence d'appel IDataObject_GetData_Proxy dans le second 7zFM masqué. Le témoin visible 7zFM vers 7zFM et la copie PCManFM vers un dossier 7zFM sont restés fonctionnels. Dans la première série, Échap sur le dialogue entrant a nécessité la sonde IDCANCEL. Après activation par clic sur la barre de titre, Échap seul a fonctionné. La deuxième série valide directement Échap puis Entrée sans la sonde, avec contrôle des deux membres.

- Wine 11.0 — [tracé](evidence/11-trace.json), [répétition](evidence/11-key.json), [PCManFM](evidence/11-pc.png), [nom Unicode](evidence/11-uri.png), [menu Xfe](evidence/11-xfe-choice.png).
- Wine 12.0-rc3 — [tracé](evidence/12-trace.json), [répétition](evidence/12-key.json), [PCManFM](evidence/12-pc.png), [nom Unicode](evidence/12-uri.png), [menu Xfe](evidence/12-xfe-choice.png).

## Fonctionnement de 0005

Cette adaptation du brouillon local D:/ArchiOS/r23/generate_patch5.py utilise la [spécification XDND](https://www.freedesktop.org/wiki/Specifications/XDND/), la consultation de format [QueryGetData](https://learn.microsoft.com/en-us/windows/win32/api/objidl/nf-objidl-idataobject-querygetdata) et [PanelDrag.cpp de 7-Zip 26.02](https://github.com/ip7z/7zip/blob/26.02/CPP/7zip/UI/FileManager/PanelDrag.cpp#L1112). Mode copie uniquement. Le producteur recherche la cible XdndAware, vérifie le renvoi XdndProxy, possède XdndSelection et publie les listes de types et d'actions. Les messages Status et Finished de la fenêtre X11 privée sont traités même sans HWND associé. Le pilote réutilise export_hdrop pour text/uri-list. Les traces de l'essai Unicode ont des séparateurs / littéraux et les caractères spéciaux encodés.

**C1.** Le format privé 7-Zip::GetTransfer est consulté une fois au démarrage du geste. Le prototype reconnaît les métadonnées des fichiers physiques de 7-Zip 26.02. Il autorise alors une lecture CF_HDROP sur demande de prévisualisation, mise en cache pour le geste. Cette dépendance applicative doit être isolée avant toute généralisation. Le format physique des autres applications reste à étudier.

**C2.** Pour les éléments temporaires ou inconnus, aucune lecture CF_HDROP au survol. Les traces Xfe montrent QueryGetData, XdndDrop, SelectionRequest, une seule lecture CF_HDROP, puis XdndFinished. L'appel OLE reste en cours et le support de données reste vivant pendant l'attente, bornée à 30 secondes. Le délai d'expiration et le nettoyage de tous les dossiers temporaires n'ont pas été éprouvés. Le transfert de métadonnées propre à 7-Zip est distinct du contenu de CF_HDROP.

**Limite de PCManFM.** [libfm](https://github.com/lxde/libfm/blob/master/src/gtk/fm-dnd-dest.c#L930) demande les URI pour déterminer si le survol est acceptable. Sans URI, les essais virtuels finissent par XdndLeave, sans XdndDrop ni appel CF_HDROP. Pour ce cas, utiliser Extraire dans 7-Zip. Aucun fichier fictif n'est annoncé.

## Limites et coût

- Deux gestes successifs sur la même cible avec une confirmation ouverte laissent un seul dialogue, puis l'annulation conserve le ZIP. La deuxième source envoie XdndEnter mais aucun deuxième XdndDrop. Ce cas ne qualifie pas deux threads concurrents.
- Une variante instrumentée séparée poste WM_CLOSE juste avant le message de dépôt différé dans une seule fenêtre de test. Sur chaque moteur, destruction de la cible, une réponse de refus, aucun dispatch ni fichier écrit. La fermeture forcée du client PCManFM pendant la confirmation provoque BadWindow sur XSendEvent, intercepté dans cette variante. Le ZIP reste intact et la cible répond encore. [Sonde 11](evidence/11-probe.json) et [sonde 12](evidence/12-probe.json).
- Temps du contrôle de destination 0004 pendant un glisser rapide, de la conversion des coordonnées à la sortie du contrôle d'erreur X11. Sur 11.0, 160 appels, médiane 3,17 ms, P95 6,15 ms. Sur 12.0-rc3, 156 appels, médiane 3,17 ms, P95 4,34 ms. Les mesures incluent les requêtes de géométrie. Elles ne mesurent pas un XSync isolé. Le XSync de réponse entrante appartient à 0002. Un seul trajet par moteur sur Xvfb, sans extrapolation au matériel.
- Pas de qualification XShape, DPI multiples, XWayland, cible proxy réelle, déplacements, liens ou suite complète R2.1. Avant intégration, étudier le clic Xfe, le coût des requêtes X11, la validation des données de sélection, la perte de sélection et la réduction des attentes synchrones. Aucun déploiement système.

## Reproduction et preuves

Les cinq patchs s'appliquent dans l'ordre. 0001 et 0003 sont ici, 0002 et 0004 dans ../experimental par version. [0005 pour 11.0](wine-11.0/0005-outbound-xdnd.patch) et [0005 pour 12.0-rc3](wine-12.0-rc3/0005-outbound-xdnd.patch). ABI privées 230111 et 230112. Conserver impérativement ensemble user32.dll, ole32.dll, win32u.so et winex11.so, chacun dans une copie de la distribution cible. Les chemins des modules effectivement mappés par 7zFM et leurs empreintes sont contrôlés.

- [build.sh](build.sh) décrit une reconstruction hors arbre avec les outils de [R2.3](../RESULTATS.md). Exemple depuis ce répertoire, sous Linux avec répertoire de sortie neuf et extérieur aux sources, `bash build.sh wine-11.0 /sources/wine-11.0 /tmp/wce-c1-11`. La compilation effectuée a utilisé les répertoires incrémentaux isolés du laboratoire. Les 13 empreintes de sources par version ont été vérifiées contre l'application séparée de la série. Le script de reconstruction à neuf a été contrôlé syntaxiquement.
- Le laboratoire reprend les conventions de session de R2.3. [session.sh](session.sh) crée les données synthétiques. [repeat.sh](repeat.sh) lance la série clavier dans le bureau isolé. Déposer ces scripts sous /tmp et les pilotes Python dans /tmp/zipcase avec replay.py et drag.py de la campagne précédente. Les scripts shell lancés après session.sh ont besoin du même environnement RUN, PATH, DISPLAY et WINEPREFIX. [overlap.py](overlap.py) et [extra.py](extra.py) gèrent les gestes rapprochés et la fermeture de source. [probe.py](probe.py) et [limits.py](limits.py) sont réservés à une compilation de test, avec WCE_LAB_CLOSE=1 uniquement sur le processus 7zFM du dossier wfm. La sonde ne figure pas dans les patchs candidats.
- Les modules, archives et journaux bruts sont sous D:/ArchiOS/r23-build/{11,12}, dossiers c1d, test-c1d-trace, test-c1d-key, probe et test-probe. Depuis ce dossier de recherche, `python -B verify_limits.py` vérifie les deux séries ainsi que la sonde, puis régénère les extraits. Les contrôles hors ligne ne relancent pas les interfaces.
