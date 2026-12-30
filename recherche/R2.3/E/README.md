# ArchiOS WCE · R2.3-E

Deux expériences locales indépendantes. Les résultats portent sur Wine 11.0 et 12.0-rc3 avec les modules D1. Les adaptations de FOX et d'OLE n'ont pas encore été testées ensemble.

| Expérience | Témoin | Variante |
|---|---:|---:|
| Menu Xfe au clic synthétique sous XWayland rootful | 0/6 copies | 6/6 copies |
| Xfe au clavier | 2/2 copies | 2/2 copies |
| Échap pendant le survol Xfe | 2/2 annulations | 2/2 annulations |
| 7-Zip vers PCManFM standard, fichier physique sous XWayland rootless | 0/2 copies | 2/2 copies |

Les contrôles d'intégrité portent sur les fichiers conservés. Les échecs au clic du témoin ont un XdndFinished refusé. Les deux échecs rootless démarrent bien DoDragDrop et n'atteignent pas XdndEnter.

## E1 · FOX 1.6.57 et Xfe

Le [protocole X11](https://www.x.org/releases/current/doc/xproto/x11protocol.pdf#page=42) précise le rôle de l'heure de la dernière capture. Dans FOX, FXPopup::onMap peut libérer le pointeur avant un nouvel événement utilisateur. FXWindow::grab peut employer CurrentTime, puis FXWindow::ungrab envoie encore l'heure du précédent événement. Le [patch](fox-menu.patch) réserve CurrentTime aux libérations des FXMenuPane et de leurs sous-classes. Il couvre tous ces menus, y compris hors glisser-déposer. Aucun LD_PRELOAD. Les autres appels gardent leur comportement initial.

Même Xfe, même Wine et même série avec deux bibliothèques issues de la même compilation Debian fox1.6 1.6.57-1, avant et après modification de FXWindow.cpp. Contrôle du chargement via /proc et SHA-256. Par version et variante, clic rapide et clic lent sur fichier physique, clic lent sur membre ZIP, clavier sur fichier physique et Échap. Aucun appel GetData_Proxy observé dans la seconde fenêtre masquée. Le membre du ZIP reste différé jusqu'au dépôt. Les erreurs X de fermeture après arrêt de l'affichage sont hors des intervalles mesurés.

Pour reproduire, construire la bibliothèque avec les options de debian/rules et --disable-static, make -C src -j5, garder la bibliothèque déréférencée, appliquer fox-menu.patch avec patch -p1 et recompiler. Déposer libFOX-1.6.so.0 dans /tmp/E/base et /tmp/E/fix du banc D. Lancer test.sh 11 puis test.sh 12 sur deux préfixes jetables avec les variables de la série D. Le PID est identifié par les arguments de Xfe car la fenêtre ne publie pas de PID. Les séries ont été exécutées en parallèle et le témoin a repris juste avant le premier geste après correction de cette identification.

## E2 · Bureau Wine et XWayland rootless

[Weston](https://wayland.pages.freedesktop.org/weston/toc/running-weston.html) 14.0.2 imbriqué sur Xvfb :119, backend X11, pixman, desktop-shell, 1300 × 820. XWayland 24.1.6 lancé par Weston avec -rootless. Le premier démarrage échouait dans la création du cadre de fenêtre. WESTON_DATA_DIR pointant vers le répertoire de ressources de Weston a permis le démarrage. Le préfixe neuf a échoué à l'initialisation. La campagne utilise les deux préfixes de laboratoire D fonctionnels. PCManFM est un client X11 avec libfm-gtk3 système, confirmé dans pc.maps. Aucun client Wayland natif qualifié.

Le pont C1 n'examinait XDND que quand WindowFromPoint renvoyait NULL. Un HWND de bureau sans cible OLE active empêchait la recherche de la cible Linux. 0008 autorise cette recherche et évite de l'interrompre à chaque mouvement sur le bureau. Une cible OLE active reste prioritaire. La comparaison soutient ce diagnostic sans journalisation directe de la valeur du HWND.

Appliquer 0008-11.patch ou 0008-12.patch sur la pile C1 avec 0006 et 0007 de D. Recompiler dlls/ole32/x86_64-windows/ole32.dll avec make -W sur le chemin absolu de ole2.c, déposer dans /tmp/E/11.dll et /tmp/E/12.dll. root-test.sh requiert le bureau isolé déjà préparé, PCManFM à droite, dossier physique à gauche, écrans et positions fixes. Prévoir un dossier de résultats vierge. Le geste passe par le serveur X11 extérieur. Les quatre essais retenus démarrent sur l'icône, après redémarrage de 7-Zip. Les essais préparatoires dont une entrée en renommage et une copie exploratoire ne sont pas comptés. Les DLL de laboratoire ont été rétablies après les essais.

## Preuves et limites

Depuis ce dossier, exécuter python verify.py D:/ArchiOS/r23-build et python root_verify.py D:/ArchiOS/r23-build. Voir [verified.json](verified.json) et [root_verified.json](root_verified.json). Les traces sont dans les répertoires 11 et 12 sous test-d1-wayE-base et test-d1-wayE-fix, puis dans E/rootE pour Weston.

Avant intégration, tester les deux corrections ensemble, les autres menus FOX, une souris réelle, le bureau Wine et les cibles OLE enregistrées, les dépôts masqués, les erreurs de copie et les régressions R2.1/R2.2. Le transfert virtuel vers PCManFM standard reste ouvert. Le [code libfm](https://github.com/lxde/libfm/blob/master/src/gtk/fm-dnd-dest.c) demande la liste des sources au survol. 0008 ne modifie pas ce mécanisme. Aucune extraction virtuelle anticipée n'a été ajoutée.
