# ArchiOS WCE · R2.3-D

Campagne locale de laboratoire, sans intégration. Wine 11.0 et 12.0-rc3, 7zFM de C1, Debian trixie. Les 24 copies ci-dessous sont nouvelles et indépendantes du décompte de C1. Les six échecs au clic et les deux refus du témoin sont comptés séparément.

| Configuration | 11.0 | 12.0-rc3 |
|---|---:|---:|
| Xvfb, PCManFM 1.4.0-1 avec libfm d'origine, membre ZIP | 0/1 | 0/1 |
| Xvfb, libfm adaptée, PCManFM physique, ZIP, Unicode | 3/3 | 3/3 |
| Xvfb, Xfe, clavier, physique et ZIP | 2/2 | 2/2 |
| XWayland, libfm adaptée, PCManFM physique et ZIP | 2/2 | 2/2 |
| XWayland, Xfe, clavier, physique et ZIP | 2/2 | 2/2 |
| XWayland, Xfe, clics synthétiques ordinaires | 0/3 | 0/3 |
| XWayland, Xfe, mêmes clics avec horodatage expérimental | 3/3 | 3/3 |

Les six Échap pendant le survol ont relâché la sélection sans dépôt. Aucune trace GetData_Proxy dans la seconde fenêtre Wine masquée, ni dialogue Add to Archive sur les gestes sortants comptabilisés. Sur Xvfb les quatre contrôles par version passent (archive vers 7-Zip, PCManFM vers dossier 7-Zip, annulation et confirmation vers ZIP). Les suites complètes R2.1 et R2.2, les fermetures brutales et les gestes simultanés restent à rejouer sur cette combinaison.

## D1 · Quand demander le fichier

Avec la même pile Wine D1, le témoin demande les URI avant le dépôt puis reçoit un refus de prévisualisation et termine par Leave. Les chemins de [libfm](https://github.com/lxde/libfm/blob/master/src/gtk/fm-dnd-dest.c) ont été étudiés sur la source Debian 1.4.0-2. Le correctif 0006 annonce une capacité privée sur la fenêtre source. Dans le seul PCManFM du laboratoire, libfm-1.4.0.patch et WCE_LAB_COPY=1 acceptent la copie sur un dossier local et demandent les URI au dépôt. La trace virtuelle confirme QueryGetData, Drop, demande de sélection, GetData puis Finished accepté. La fin de copie GIO déclenche [gtk_drag_finish](https://docs.gtk.org/gtk3/func.drag_finish.html). Voir aussi le [protocole XDND](https://www.freedesktop.org/wiki/Specifications/XDND/).

Le marqueur s'applique aussi aux fichiers physiques. Cette voie privée accepte un seul fichier ordinaire local, sans remplacement, et contourne la gestion normale de copie de libfm. Le marqueur X11 ne prouve pas l'identité de la source. Les changements de chemin entre contrôle et copie, gros fichiers dépassant le délai Wine, erreurs et annulations pendant la copie restent à traiter. Aucun déploiement système. Le témoin compare la bibliothèque Debian à une reconstruction modifiée, sans témoin reconstruit à l'identique.

## D2 · Clics Xfe

Xfe 2.0.1 utilise un menu FOX après réception des URI. FOX 1.6.57, FXPopup::onMap et FXWindow::ungrab. La [spécification X11](https://www.x.org/releases/current/doc/xproto/x11protocol.pdf#page=42) décrit le rejet silencieux des libérations trop anciennes. Dans la trace rapide Wine 11, la capture concerne 0x0180099c, le clic arrive sur cette fenêtre avec l'entrée comme enfant. Avec CurrentTime, le clic arrive directement sur une entrée sans enfant. Les lignes xtrace sont conservées dans les JSON. Un clic immédiat et un clic posé sur fichier physique, puis un clic posé sur membre ZIP par moteur. La première tentative lente a échoué dans le script après le geste par masquage de la variable Xlib. Elle est exclue et rejouée sous physical-xfe-retry-slow.

fox-clock.c modifie toutes les libérations XUngrabPointer du seul processus Xfe testé. C'est une expérience diagnostique. Il faut isoler la correction dans FOX au niveau du menu, comparer avec une véritable souris et tester les autres menus avant toute diffusion. Aucun changement de Wine pour ce diagnostic.

## D3 · Temps du contrôle complet en millisecondes

| Moteur | Référence N | Médiane | P95 | 0007 N | Médiane | P95 |
|---|---:|---:|---:|---:|---:|---:|
| 11.0 | 148 | 3,145 | 14,010 | 155 | 0,279 | 0,938 |
| 12.0-rc3 | 146 | 3,166 | 15,009 | 157 | 0,302 | 1,023 |

Un balayage Xvfb par configuration, deux moteurs lancés en parallèle, cibles positives uniquement. Les queues de distribution dépendent de la charge. 0007 interroge le premier enfant sous le point par XTranslateCoordinates à chaque niveau, sans cache, au plus 16 niveaux. Retour à la recherche précédente sur les fenêtres internes de sélection ou de confinement. Refus en cas d'erreur. Tester les fenêtres InputOnly, XShape, les cadres profonds, DPI et plusieurs écrans. Le premier lot fast avait les mêmes binaires que slow et a été exclu. fast2 a été recompilé avec make -W, contrôlé par désassemblage puis par empreintes des modules chargés.

## D4 · Portée du test

Weston 14.0.2 headless avec pixman et XWayland 24.1.6 rootful, Openbox 1300 × 820, applications X11 des deux côtés. Restent les fenêtres rootless, le passage X11 vers une application Wayland native, le pilote Wine Wayland et un bureau matériel ArchiOS. Docker Desktop a servi de banc d'essai.

## Relecture et reproduction

Depuis le dossier D, lancer `python verify.py D:/ArchiOS/r23-build`. Les JSON par moteur enregistrent modules chargés, empreintes des gestes, événements et mesures. Les traces et captures locales sont dans les dossiers 11 et 12, sous test-d1-stock, test-d1, test-d1-way, test-d1-wayclock, test-slow et test-fast2. Le contrôle vérifie les fichiers conservés en plus des captures de leur empreinte au moment du geste.

1. Repartir de copies jetables de C1 c1d. Appliquer 0006 puis 0007 du moteur concerné avec patch -p1. Recompiler winex11.so avec make -W sur les chemins absolus de event.c et window.c. Conserver win32u.so, user32.dll et ole32.dll du même c1d. Pour slow omettre 0007. Pour les mesures utiliser les sondes de bench.py sur les sources générées par generate.py avec D:/ArchiOS/r23-build/D en argument.
2. Sur libfm Debian 1.4.0-2 appliquer le patch -p1, sh autogen.sh, ./configure --with-gtk=3 --prefix=/usr --disable-gtk-doc puis make. Copier uniquement src/.libs/libfm-gtk3.so.4 déréférencé dans /tmp/d1. Compiler le diagnostic avec gcc -shared -fPIC fox-clock.c -ldl -o /tmp/fox-clock.so.
3. Dans une nouvelle copie du banc C1 isolé, déposer les scripts shell de D dans /tmp, générer les scripts souris avec python mouse.py ../C1 DOSSIER_SORTIE et les placer avec sweep.py dans /tmp/zipcase. Préparer les modules et sha256 dans /tmp/modules/VERSION/{d1,slow,fast2}, Weston et XWayland sous /tmp/d4/tools. Utiliser l'environnement utilisateur 10001 de C1 avec HOME=/tmp/archios, DISPLAY=:101 ou :102, préfixe et PATH du moteur, WINEDEBUG=-all, LANG=C.UTF-8. Lancer bash /tmp/series.sh VERSION d1-stock d1 d1-way d1-wayclock slow fast2 dans un banc vierge. Les scripts refusent de recréer un dossier de résultats existant.
4. Après les mesures les deux arbres de compilation ont retrouvé leurs 13 fichiers de référence et leurs pilotes c1d identiques octet pour octet. Les conteneurs de test et de compilation ont été arrêtés.

La priorité suivante est un correctif FOX limité et un test rootless. L'adaptation libfm reste optionnelle et le cas PCManFM standard reste ouvert.
