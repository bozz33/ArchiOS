# R2.3-J — Reprise rapide et durée de vie des offres

Banc isolé de [R2.3-I](../I/README.md), 7zFM 26.02 sous Wine 11.0 et 12.0-rc3, XWayland et Mutter 48.7, cible PCManFM Wayland avec libfm H. Les gestes sont synthétiques. La pause de 1,5 s a été supprimée. Le banc vérifie que la sélection est libre, replace le pointeur et appuie sur le bouton. Les délais de mouvement restent nécessaires à l’automatisation. Les intervalles réellement mesurés figurent dans [verified.json](verified.json).

## Diagnostic

Le membre de test est alpha.txt, 21 octets. À chaque série, observe.c enregistre XFixesSelectionNotify, l’état du bouton échantillonné à la réception et les changements de géométrie des fenêtres X11. Les horodatages locaux sont monotones. Les deux mesures de bouton et de propriété ne sont pas atomiques.

Sur I1 Wine 11, le premier geste de reprise a acquis XdndSelection, obtenu TARGETS et perdu la sélection après 166 ms, avec le bouton encore enfoncé. Aucun relais n’a été activé. Le [code de Mutter](https://gitlab.gnome.org/GNOME/mutter/-/blob/48.7/src/wayland/meta-xwayland-dnd.c) contrôle le bouton et la surface au changement de propriétaire. Il termine la capture quand le propriétaire disparaît.

Sur J0 Wine 12, deux gestes ont quitté OLE avant l’entrée, avec esc=1, keys=1 et DRAGDROP_S_CANCEL. Le [code de 7-Zip](https://github.com/ip7z/7zip/blob/main/CPP/7zip/UI/FileManager/PanelDrag.cpp) et le [contrat QueryContinueDrag](https://learn.microsoft.com/en-us/windows/win32/api/oleidl/nf-oleidl-idropsource-querycontinuedrag) expliquent ce résultat. La cause exacte de chaque ancien échec reste inconnue. Le bit 30 n’était pas instrumenté sur J0.

Le témoin contrôlé J1t maintient Échap pendant le début du geste suivant puis le relâche avant la cible. Deux échecs sur deux sous Wine 11 avec WM_KEYDOWN répété environ 500 ms après la première pression. Le [bit 30 de WM_KEYDOWN](https://learn.microsoft.com/en-us/windows/win32/inputdev/wm-keydown) distingue ce cas. Le patch 0016 ignore uniquement les répétitions d’une touche déjà enfoncée au début de DoDragDrop. Une nouvelle pression annule toujours. Si Échap reste enfoncé au relâchement du bouton, le dépôt est annulé. Ce changement de comportement est expérimental, activé par WCE_LAB_ESCAPE_EDGE uniquement.

## Résultats par paire complète

Une paire réussie exige une première entrée annulée puis une nouvelle entrée avec copie conforme et XdndFinished positif. Une copie suivant une première entrée manquante ne valide pas la paire.

| Série | 11.0 | 12.0-rc3 |
|---|---:|---:|
| I1, référence | 1/3 | 3/3 |
| J0, traces OLE | 4/4 | 2/4 |
| J1t, 0015 et gestes ordinaires | 5/5 | 5/5 |
| J1t, Échap prolongé puis relâché | 0/2 | non testé |
| J2b, 0015 + 0016, Échap prolongé puis relâché | 2/2 | 2/2 |
| J2b, gestes ordinaires | 2/2 | 2/2 |
| J2b, maintien jusqu’au relâchement du bouton | 1 annulation attendue | 1 annulation attendue |

Les séries ordinaires fluctuent. Le succès de J1t sans 0016 interdit d’attribuer à ce dernier toutes les améliorations. Les essais avec Échap prolongé isolent un mécanisme reproductible. Ils ne prouvent pas la disparition de toutes les pertes d’entrée.

## Isolation et nettoyage

Le stockage gesture hérité de 0013 est déjà local au thread. Le patch 0015 conserve le premier nom annoncé sur les demandes répétées, exige un répertoire privé de session créé par le superviseur et garde un sous-répertoire par offre. Le banc retire la copie temporaire après vérification de la réception et de la fin XDND. Le superviseur retire la racine vide, conserve les cas ambigus et ne balaie jamais /tmp.

Six tests isolés couvrent la récupération hors ligne d’un témoin après sortie brutale du producteur, deux racines distinctes, le remplacement de racine, les liens symboliques et physiques et le contenu inconnu. La fonction clean exige un espace de test au repos et l’identité de la racine initiale. Aucune récupération automatique après perte simultanée du superviseur et de la source. Les tests ne couvrent pas la réentrée OLE concurrente réelle. Les restrictions de I demeurent, notamment un seul fichier ASCII de 16 Mio au plus. Le même membre est utilisé pour les deux gestes. La non-substitution repose ici sur les propriétaires, répertoires et générations distincts et le SHA-256. Conserver aussi le test alpha/beta de H.

## Reproduction

1. Reprendre les sources I1. probe.py produit J0 dans le dossier J du répertoire de compilation. generate.py génère J1t et 0015. repeat.py transforme ensuite J1t en J2b et génère 0016. Passer la racine de compilation en argument. Conserver chaque compilation séparément. Les patchs 0015 puis 0016 ont été appliqués sans tolérance sur I1 et comparés aux sources compilées pour les deux versions. Utiliser le même protocole de compilation et de contrôle des quatre modules que sous I.
2. Compiler `gcc -Wall -Werror -O2 observe.c -o jobs-x -lX11 -lXfixes`. Sur le banc jetable uniquement, installer cet observateur sous /tmp avec gowner.py de G. Exécuter `python prepare.py DOSSIER_EXISTANT 4` et copier les lanceurs générés dans /tmp. Lancer Mutter comme sous I avec RUN=/tmp/wce23/11/mutterJ, WAYLAND_DISPLAY=wce-j, DISPLAY=:120 et INNER=:4 exportés. Adapter les numéros des écrans et les coordonnées. Préparer archive/test.zip et pc vide.
3. Depuis RUN, avec le compte de laboratoire, exécuter par exemple `COUNT=5 HOLD=1 WCE_LAB_ESCAPE_EDGE=1 bash /tmp/j2bmatrix.sh fixed-j2b-11-zip fixed-j2b-12-zip`. Pour i1, j0 et j1t, retirer les deux indicateurs et utiliser respectivement COUNT=3, 4 et 5. Le témoin held/held11 est une exécution distincte j1t avec HOLD=1 et COUNT=2. Utiliser un dossier vierge pour chaque répétition.
4. Vérifier avec `python3 -m unittest test_supervise` sous Linux et `python verify.py D:/ArchiOS/r23-build` sur les preuves locales J/mutterJ. Les journaux complets et binaires restent locaux. Aucun changement de la branche principale ou de l’image système.
