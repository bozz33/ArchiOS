# R2.3-H — Reprise après annulation sous Mutter

Le geste A présente alpha.txt puis est annulé par Échap. Le geste B présente beta.txt. Une copie réussie exige uniquement beta.txt et son SHA-256 attendu. Une destination vide après B compte comme un refus.

## Résultats du laboratoire

| Source | Bibliothèque de PCManFM Wayland | Résultat de B |
| --- | --- | --- |
| PCManFM X11, sans Wine | libfm 1.4.0 recompilée sans modification | alpha.txt reçu à tort, une seule requête URI pour deux entrées |
| PCManFM X11, sans Wine | libfm corrigée | beta.txt reçu, deux requêtes URI |
| 7zFM G3 (0012) | libfm corrigée | 2/2 reprises |
| 7zFM H2 (0013) | libfm du système | 2/2 refus, aucun fichier déposé |
| 7zFM H2 (0013) | libfm corrigée | 4/4 reprises et 4/4 copies ordinaires |

Les essais Wine couvrent 11.0 et 12.0-rc3 avec le pilote X11, XWayland et Mutter 48.7 imbriqué sur Xvfb. La cible tourne avec GDK_BACKEND=wayland sans DISPLAY. Les deux séries longues rejouent annulation, beta, alpha, beta, annulation, beta. Les quatre séries courtes s’arrêtent après les deux premiers gestes. Les huit annulations Wine ont laissé la destination vide. Pour les copies réussies, le vérificateur contrôle la requête URI, la fin Wayland, XdndFinished, le nom et le SHA-256. La sélection X11 est libre au contrôle une seconde après chaque geste. Les empreintes des quatre modules chargés sont comparées aux binaires de chaque variante.

## Cause et portée

Dans GTK 3.24.49, gdk/wayland/gdkdevice-wayland.c réemploie le contexte de destination du siège. Dans libfm 1.4.0, src/gtk/fm-dnd-dest.c conserve les chemins en cache lorsque le contexte reste identique. Les deux chemins de sortie drag-leave étaient vides. Le [signal GTK drag-leave](https://docs.gtk.org/gtk3/signal.Widget.drag-leave.html) peut précéder le dépôt valide. La [modification libfm](libfm-1.4.0-leave.patch) marque donc la sortie et invalide le cache au mouvement suivant. Une réponse URI encore attendue doit être écartée. Si cette réponse n’arrive jamais, la reprise peut rester bloquée. Ce cas reste à instrumenter.

La reproduction sans Wine et la réussite de G3 avec libfm corrigée attribuent la reprise à la bibliothèque de réception. PCManFM ne requiert aucune modification de son exécutable. Le correctif libfm reste une expérience séparée, chargée uniquement dans le processus cible. Deux essais préliminaires avec clic de présélection puis Ctrl ont entraîné la disparition de cette cible et une erreur GLib côté source. La cause exacte reste ouverte. Le témoin comparatif désélectionne les éléments avant chaque geste dans les deux variantes.

Le correctif [0013 pour 11](0013-11.patch) et [pour 12](0013-12.patch) ajoute une génération par offre et par thread, attachée à l’état source du pilote. La sortie, le changement de cible et la réinitialisation invalident les données. Un rappel synchrone de récupération doit retrouver la même génération et le propriétaire de sélection. Le verrou reste actif durant une réentrée. Ces gardes locales ne fournissent aucun identifiant de génération sur le réseau X11. Le premier prototype H1 refusait même TARGETS avant l’entrée, ce qui empêchait Mutter de construire sa source de sélection. H2 permet l’annonce anticipée des formats sans fournir le contenu. Le refus préventif de 0012 reste actif. Voir [XDND](https://www.freedesktop.org/wiki/Specifications/XDND/) et [Wayland wl_data_device](https://wayland.freedesktop.org/docs/html/apa.html#protocol-spec-wl_data_device).

## Reproduction

- Suivre le [banc G](../G/README.md). Partir de G3 et appliquer 0013 avec patch -p1 --fuzz=0. Reconstruire winex11.so et ole32.dll avec les mêmes sources G3 hors event.c. Conserver win32u.so et user32.dll. Les deux patchs ont été rejoués et les sources comparées octet par octet. generate.py régénère les deux diffs à partir de G/safe11-event.c et G/safe12-event.c.
- Compiler libfm Debian 1.4.0-2 pour GTK3, puis refaire la compilation avec le patch libfm. Placer les bibliothèques sous /tmp/hfm/{base,fixed}/libfm-gtk3.so.4. Le générateur receiver.py prend le fichier original et le chemin de sortie en arguments. La recompilation après réapplication du diff a donné la même bibliothèque.
- Adapter les identifiants de fenêtres au banc jetable. Ici RUN=/tmp/wce23/11/mutterH, DISPLAY=:120, XWayland :0, WAYLAND_DISPLAY=wce-h et XDG_RUNTIME_DIR=$RUN/rt. control.sh utilise deux fenêtres PCManFM et les témoins physical. Pour Wine, arrêter la source PCManFM et préparer pair, pc vide et archive/test.zip comme dans G. Copier owner.py de G sous /tmp/gowner.py et les scripts H sous /tmp avec le préfixe h. Les scripts remplacent les modules dans les préfixes du laboratoire. Ne jamais les lancer sur un préfixe personnel.
- Depuis RUN, lancer `bash /tmp/hmatrix.sh fixed-h2-11-pair fixed-h2-12-pair stock-h2-11-pair stock-h2-12-pair fixed-g3-11-pair fixed-g3-12-pair fixed-h2-11-zip fixed-h2-12-zip`. Vérifier les journaux puis exporter les dossiers de chaque cas sous H/mutterH. Les dossiers base et fixed du témoin Linux contiennent pc.log, maps, les inventaires *.files et le fichier reçu.
- `python verify.py D:/ArchiOS/r23-build` recalcule [verified.json](verified.json) à partir des preuves locales. Les journaux bruts et les binaires restent hors Git. Un contrôle négatif reproduisant la substitution est attendu uniquement dans le témoin Linux sans protection.

## Limites

Les deux dépôts de membre ZIP ont échoué (0/2). Le pilote a identifié un élément virtuel sans extraction au survol. Les modules de référence ont été restaurés et les deux conteneurs arrêtés. Il faut encore provoquer une perte de sélection pendant le rappel, une réponse tardive, la fermeture de la cible et une réentrée concurrente. Les résultats ne couvrent ni KWin, ni wlroots, ni le pilote Wayland natif de Wine, ni le matériel réel. La suite complète des anciennes régressions reste à rejouer avant intégration.
