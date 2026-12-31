# R2.3 — Revue des correctifs de glisser-déposer

**[Résultats de compilation et des essais X11](RESULTATS.md)** — 54 observations sur deux moteurs. Les correctifs 0002 et 0004 ont été testés séparément et ensemble.

## Développement du transfert sortant

- [C1 — producteur XDND et premiers transferts](C1/README.md)
- [D — diagnostic et fichiers virtuels](D/README.md)
- [E — Xfe et détection des cibles XWayland](E/README.md)
- [F — qualification croisée](F/README.md)
- [G — Mutter, clients Wayland et protection contre la substitution](G/README.md)
- [H — reprise après annulation et isolation des offres](H/README.md)
- [I — transfert différé des membres ZIP sous Mutter](I/README.md)
- [J — reprise rapide, Échap et nettoyage des offres](J/README.md)

Les résultats sont propres aux configurations indiquées. Les correctifs sont expérimentaux. Les mentions de publication dans les journaux précédents décrivent leur état lors des essais.

## Audit des sources

La [PR 29 de vstenv](https://github.com/dguedry/vstenv/pull/29/files) a été fusionnée dans ce projet au commit ab3cbc5. Le [compte rendu](https://github.com/dguedry/vstenv/blob/ab3cbc5/patches/wine/README.md) concerne Dolphin et Cubase 14 sur Wine Staging 11.17. Il ne démontre aucune intégration dans Wine officiel ni validation avec 7-Zip. Aucun code de cette PR importé. Vérifier la licence applicable au fichier avant toute reprise.

- Le diff diffère Drop par message privé du pilote et acquitte les copies et liens avant le retour de la cible. Il attend pour Move. Conserver le résultat final pour toutes les opérations dans le premier essai WCE et mesurer la libération du pointeur sous XWayland. Une copie annulée après acquittement pourrait être annoncée comme réussie.
- La PR possède un seul état statique en attente. Elle ne vérifie pas le retour de NtUserPostMessage et ne prévoit pas de nettoyage explicite sur destruction de la cible dans le diff. Le 0002 local traite ces deux cas. Vérifier aussi la destruction en cours de traitement et le détachement du thread.
- Le verrou logique du 0002 est propre au thread alors que [dnd_data_object](https://github.com/wine-mirror/wine/blob/wine-11.0/dlls/user32/clipboard.c#L46) est partagé par le processus. Tester deux fenêtres sur deux threads, une deuxième source et un ancien message encore en file. La sérialisation inter-threads reste à démontrer.
- Les deux solutions utilisent un message interne du pilote. Vérifier avec une cible qui filtre PeekMessage puis GetMessage que la WndProc ne reçoit aucun message de contrôle, et que le dépôt est servi une seule fois.
- Le 0002 local appelle XFlush avant X11DRV_check_error. Le [pilote](https://github.com/wine-mirror/wine/blob/wine-11.0/dlls/winex11.drv/x11drv_main.c) demande à l'appelant de synchroniser si nécessaire. [Xlib](https://www.x.org/releases/current/doc/libX11/libX11/libX11.html) distingue envoi et attente du traitement par le serveur. La variante expérimente XSync(display, False) dans les deux gardes. Mesurer le coût par XdndStatus et tester BadWindow sur disparition de la source. Cette synchronisation n'assure pas la réussite métier.
- Le 0004 parcourt des rectangles X11 et autorise explicitement le bureau virtuel. Vérifier fenêtres non rectangulaires, cadres Openbox, coordonnées négatives et écrans à DPI différents. Tester le coût du parcours à chaque mouvement. Il ne produit aucun transfert XDND sortant.

## Application des patchs

| Base | Originaux 0001 à 0003 | Original 0004 |
|---|---|---|
| Checkout local 7736055841885e460a84012193d799a8fd3be713 | Contrôle individuel OK | Contrôle individuel OK |
| Wine 11.0 | Individuel et série OK | Échec Makefile.in de ole32 et gdi_driver.h |
| Wine 12.0-rc3 | Individuel et série OK | Échec gdi_driver.h |

Le patch 0004 attend la version 110 du pilote. [11.0](https://github.com/wine-mirror/wine/blob/wine-11.0/include/wine/gdi_driver.h#L221) utilise 108 et [12.0-rc3](https://github.com/wine-mirror/wine/blob/wine-12.0-rc3/include/wine/gdi_driver.h#L228) utilise 111. Les variantes utilisent deux identifiants locaux expérimentaux 230011 et 230012. Recompiler ensemble le moteur et ses pilotes, sans mélanger les binaires des versions. Sous 11.0, adaptation du contexte du Makefile et extraction signée des coordonnées sans dépendre des macros locales de la candidate.

## Reproduction sur ce poste

Depuis ce dossier, avec Python 3 et Git, lancer dans l'ordre les commandes suivantes.

    python -X utf8 ../R2.2/verify.py
    python -X utf8 D:/ArchiOS/r23/tests/test_export_hdrop_uri.py
    python -X utf8 audit.py
    python -X utf8 variants.py

Les quatre exemples URI testent une fonction Python indépendante du code C. L'option UTF-8 évite une erreur d'affichage de 東京 sur les terminaux CP1252. Le script audit.py lit les originaux dans D:/ArchiOS/r23/patches et met en cache les fichiers touchés sous D:/ArchiOS/r23-audit. Il consigne aussi les échecs attendus dans [audit.json](audit.json). Le générateur vérifie ces empreintes, remplace les seuls 0002 et 0004 dans [experimental](experimental), puis teste dans des dossiers temporaires l'application isolée, la série et le retrait inverse avec comparaison SHA-256. [Empreintes des séries vérifiées](experimental/verified.json). Les 0001 et 0003 restent dans le laboratoire local. Les tests de série servent à repérer les conflits de texte.

## Protocole initial du banc

Compiler séparément un témoin et le seul 0004 par version. Comparer physical-xfe-solo, physical-xfe-overlay et physical-pc-overlay. Exiger zéro demande de données de la cible masquée et maintenir le succès archive-7z. Pour 0002 seul, vérifier pc-archive, pc-cancel et pc-physical, fermeture source et cible, double geste, réponse unique, annulation sans modification et SHA-256 après confirmation. Garder 0001, 0003, SetData et le producteur sortant hors de ces essais. Aucune intégration dans WCE avant ces mesures.
