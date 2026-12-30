# ArchiOS WCE · R2.3-G

**Statut expérimental.** Première copie physique vérifiée de 7zFM sous Wine/XWayland vers PCManFM GTK natif sous Mutter. Le chemin de reprise après annulation reste bloqué. Ne pas intégrer au système.

## Banc et témoins

Debian trixie, XWayland 24.1.6 rootless, Weston 14.0.2 puis Mutter 48.7 imbriqués sur deux serveurs Xvfb distincts. Le client de destination utilise GDK_BACKEND=wayland sans DISPLAY. Les événements xdg_toplevel, wl_data_device et wl_data_offer sont journalisés. Gestes synthétiques sur le serveur extérieur, rendu logiciel. Le pilote Wine utilisé est winex11. Les fichiers sont des témoins jetables.

| Source → PCManFM natif | Résultat |
|---|---|
| PCManFM X11 → Weston | Sélection acquise, aucune entrée Wayland, aucun fichier |
| PCManFM Wayland → Weston | Déplacement de alpha.txt, SHA-256 conforme, source disparue malgré Ctrl |
| PCManFM X11 → Mutter | Copie de alpha.txt, SHA-256 conforme, source conservée |
| 7zFM Wine 11 F2 → Mutter | DoDragDrop, aucune entrée XDND |

La fermeture de la fenêtre du témoin X11 a provoqué une erreur BadWindow dans mutter-x11-frames. L'assistant de décoration a été relancé avant les gestes Wine. Les deux trajectoires utilisent des fenêtres et des coordonnées adaptées au compositeur. La comparaison ne mesure pas les performances.

## 0011 · Deux conditions pour atteindre la cible

Étude du [protocole Wayland](https://wayland.freedesktop.org/docs/html/apa.html), de [XDND](https://www.freedesktop.org/wiki/Specifications/XDND/) et des sources Debian de Mutter 48.7, src/wayland/meta-xwayland-dnd.c. Le gestionnaire observe le propriétaire de XdndSelection et vérifie le bouton et le focus XWayland. À l'entrée sur une surface native, il affiche une fenêtre InputOnly, override-redirect et XdndAware, aux dimensions de cette surface. Le pilote F2 attendait une cible visible avant de prendre la sélection et ignorait InputOnly.

La variante G2 applique 0011 à F2. Les mêmes binaires sont employés sur les quatre lignes de chaque moteur. La colonne relais indique la fenêtre correspondant aux dimensions du destinataire dans l'arbre X11 pendant le survol.

| Sélection anticipée | Recherche InputOnly | Relais observé | Copies initiales, Wine 11.0 et 12.0-rc3 |
|---|---|---|---|
| Non | Non | Non | 0/2 |
| Non | Oui | Non | 0/2 |
| Oui | Non | Oui | 0/2 |
| Oui | Oui | Oui | 2/2 |

Avec la sélection seule, le propriétaire est encore présent une seconde après le relâchement. Les deux options ensemble permettent la séquence offre URI, demande du contenu, dépôt, confirmation Wayland et XdndFinished. La sélection est libérée. Les deux reprises qui ont recréé alpha.txt sans demande de données sont exclues.

## 0012 · Défaut de contenu après Échap

Avec G2 sur Wine 11, le glisser de alpha.txt annulé puis le glisser de beta.txt aux coordonnées de la seconde ligne ont produit **alpha.txt** malgré XdndFinished accepté. La trace de la deuxième opération ne contient ni requête URI Wayland ni lecture CF_HDROP. Le même geste beta isolé a produit beta.txt. Le [code libfm](https://github.com/lxde/libfm/blob/master/src/gtk/fm-dnd-dest.c) conserve une liste de fichiers associée au contexte, et les deux gestionnaires de sortie sont vides dans la source Debian 1.4.0-2. La réutilisation de cette liste est une hypothèse cohérente avec les traces. L'attribution précise entre GTK, libfm et le compositeur reste ouverte.

G3 ajoute 0012. Il efface les données de prévisualisation quand la cible change et bloque le dépôt vers un relais InputOnly sans demande et données actuelles. La prise de sélection anticipée est limitée aux sources physiques reconnues. Ces mesures sont spécifiques au laboratoire. L'identité du relais et du demandeur X11 n'est pas authentifiée. Une application qui attend le dépôt pour demander les URI peut être refusée.

| G3, deux moteurs | Résultat |
|---|---|
| alpha.txt, 13 octets, puis beta.txt, 25 octets | 4/4 copies avec SHA-256 et source conservée |
| Échap pendant un nouveau glisser de alpha.txt | 2/2 sans dépôt |
| beta.txt juste après Échap | 2 refus préventifs, aucune copie, aucune substitution |
| Membre du ZIP | 0/2 copies, aucune extraction au survol |

Les refus préventifs ne sont pas comptés comme réussites de transfert. Une seconde après chaque geste G3, XdndSelection est libre. Les tests sur les deux moteurs utilisent des processus PCManFM frais et le même ordre. Sur G2, le client de destination avait disparu après l'essai ZIP Wine 11 et Mutter signalait un format non pris en charge. La cause de cette sortie demeure inconnue. L'essai ZIP Wine 12 de G2 est exclu car le destinataire était absent. G3 a rejoué les deux essais avec un client présent.

## Dossiers et reproduction

Les preuves brutes sont sous D:/ArchiOS/r23-build/G/westG et D:/ArchiOS/r23-build/G/mutterG. Les binaires sont dans les sous-dossiers 11/g2, 11/g3, 12/g2 et 12/g3 du répertoire de compilation. Depuis ce dossier, lancer `python verify.py D:/ArchiOS/r23-build` pour recalculer [verified.json](verified.json). Le vérificateur conserve les échecs attendus et contrôle les empreintes des modules chargés, les transferts et les libérations de sélection.

- Sur les copies F2 de R2.3-F, appliquer 0011 puis 0012 avec patch --fuzz=0 -p1 pour chaque version. Les deux séries ont été réappliquées et comparées octet par octet aux sources compilées. Forcer la reconstruction de ole32.dll et winex11.so avec make -W sur ole2.c, event.c et window.c, garder win32u.so et user32.dll de F2. Les variables WCE_EARLY_SELECTION et WCE_INPUT_RELAY activent les expériences. Les laisser absentes hors laboratoire.
- controls.sh conserve les commandes de démarrage, dépendantes de la résolution, des identifiants de fenêtre et des paquets extraits dans /tmp/gm et /tmp/d4. Les deux compositeurs sont actifs pendant la comparaison. Les scripts ne constituent pas un installateur. Le client PCManFM natif doit rester à gauche, en 470 × 587 à +35+117. Le serveur XWayland de Mutter utilise :1, le serveur extérieur :120.
- Dans le banc jetable avec l'utilisateur 10001, copier app.sh, drag.sh, owner.py, zip.sh, pair.sh et pair-drag.sh respectivement sous /tmp/gapp.sh, /tmp/gdrag.sh, /tmp/gowner.py, /tmp/gzip.sh, /tmp/gpair.sh et /tmp/gpd.sh. La série principale est lancée par bash series.sh VERSION g2 base relay early both, puis zip-series.sh VERSION g2 both. Pour G3, safe.sh VERSION JOURNAL_GTK utilise le journal du destinataire actif. Préparer les témoins pair/alpha.txt et pair/beta.txt avec les données des essais, et archive/test.zip. Le script de vérification dépend des noms de la campagne enregistrée.
- Les arbres c1d et modules de référence D1 ont été restaurés. Les liens provisoires de Mutter ont été retirés du conteneur et les deux conteneurs arrêtés. Aucun déploiement ni publication.

La suite prioritaire est de reproduire la substitution entre deux applications Linux sous Mutter avec deux fichiers distincts, puis d'isoler la durée de vie du contexte GTK. Conserver le refus préventif jusqu'à validation de la reprise. Les suites X11 complètes, Weston avec les nouveaux patchs, les applications Wayland demandant les données tardivement et le matériel réel restent à qualifier.
