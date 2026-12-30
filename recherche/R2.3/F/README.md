# ArchiOS WCE · R2.3-F

Qualification partielle en laboratoire. Les deux priorités P0 ont un résultat positif dans les scénarios testés. La cible GTK native sous Weston reste bloquée. Pas de gel du moteur.

## Comparaison

Les trois variantes partent de la pile D1 (0001 à 0007), avec Wine 11.0 et 12.0-rc3, 7zFM 26.02, le correctif FOX de E et PCManFM d'origine. Le lancement de PCManFM utilise sa libfm système, vérifiée dans /proc. La bibliothèque FOX locale ne concerne que Xfe. Aucun LD_PRELOAD. XWayland rootful dans Weston avec Openbox. Les gestes sont synthétiques.

| Essai sur les deux moteurs réunis | F0 avec 0008 | F1 ajoute 0009 | F2 ajoute 0010 |
|---|---:|---:|---:|
| ZIP vers PCManFM standard, alpha.txt | 0/2 | 2/2 | 2/2 |
| Physique et nom Unicode vers PCManFM | 4/4 | 4/4 | 4/4 |
| Xfe clic rapide ou lent, physique et ZIP | 6/6 | 6/6 | 6/6 |
| Xfe clavier, physique et ZIP | 4/4 | 4/4 | 4/4 |
| Échap au survol physique | 4/4 | 4/4 | 4/4 |
| 7-Zip interne, copie entrante, annulation et confirmation | 8/8 | 8/8 | 8/8 |

La série finale F2 compte 16 copies sortantes et 2 copies supplémentaires de reprise vers PCManFM. Chaque copie est vérifiée sur le fichier reçu et le relevé au moment du geste. Le membre ZIP de 21 octets est distinct du fichier physique homonyme de 13 octets. Les essais Unicode portent sur le fichier physique. Les fichiers ZIP et les rapports de confirmation ont été contrôlés. Dans les journaux d'automatisation des parcours principaux, 2 lignes BadWindow sous F0 et 3 sous F1 lors de requêtes X_QueryTree, aucune sous F2. L'origine exacte de ces messages reste à isoler. Les campagnes R2.1/R2.2 complètes restent à rejouer.

## Pourquoi XDirectSave

Le [code libfm](https://github.com/lxde/libfm/blob/master/src/gtk/fm-dnd-dest.c), examiné localement en version Debian 1.4.0-2, demande les URI pendant le survol. Sans cette liste, F0 termine par XdndLeave. Le [protocole XDS](https://www.freedesktop.org/wiki/Specifications/XDS/) permet d'annoncer un nom puis de recevoir la destination au dépôt. Le prototype 0009 sélectionne ce format pour la classe Pcmanfm et garde text/uri-list pour Xfe. Le fichier est écrit par la source dans le répertoire proposé par PCManFM. Le gestionnaire répond au transfert via XDND.

Le nom est lu sur la sélection unique SysListView32 du thread 7-Zip, après vérification de ses métadonnées GetTransfer, et placé dans le titre de la fenêtre de suivi privée. Cette méthode est spécifique à l'interface testée. Les traces montrent XdndDrop, ConvertSelection, réception de la demande par Wine, une lecture CF_HDROP, publication par lien sans remplacement, réponse S, SelectionNotify et XdndFinished accepté. Aucune lecture CF_HDROP virtuelle au survol. Le dossier temporaire de 7-Zip reste disponible jusqu'à la lecture effective. Le nettoyage exhaustif après expiration reste à qualifier.

**Limites de sécurité.** 0009 est exclusivement destiné au laboratoire isolé. WCE_LAB_XDS_DIR borne l'URI à un dossier de test préautorisé sous /tmp/wce23. Un seul fichier ordinaire, nom ASCII simple de 240 caractères maximum, 16 Mio maximum. Le nom extrait doit correspondre au nom annoncé. Ni la classe X11 ni les propriétés du client ne prouvent son identité. Le mécanisme ne lie pas encore strictement chaque requête à la cible et à l'offre courantes. La copie synchrone, la gestion des chemins et la sélection de l'application demandent une conception de production. Ne pas généraliser en acceptant directement une URI fournie par un client X11.

## Fermeture et concurrence

Sous F1, fermeture de Xfe avant de relâcher le bouton sur le bureau isolé. La fenêtre 7-Zip révélée a ouvert Add to Archive avec 4 appels IDataObject_GetData_Proxy par moteur. Les deux parcours interrompus test-f1-way-stock-edge restent archivés. Les dialogues ont été annulés.

0010 annule le passage XDND vers une nouvelle cible OLE si les coordonnées n'ont pas changé. La série F2 montre 0 appel sur chaque fenêtre arrière et une copie correcte au geste suivant. Ce garde peut aussi annuler une transition légitime sans mouvement. Le cas de la fermeture avec mouvement résiduel reste ouvert.

Les deux moteurs conservent le fichier existant lors d'une collision (réponse E), annulent le survol virtuel sans extraction, gardent un seul dialogue lors du second geste et conservent le ZIP après fermeture de la source PCManFM pendant la confirmation. Ces contrôles sont distincts des 16 copies principales.

## Cible Wayland native

Deux gestes physiques sur Wine 11.0 F1, dans Weston 14.0.2 imbriqué sur Xvfb. XWayland rootless pour 7-Zip. PCManFM lancé sans DISPLAY avec GDK_BACKEND=wayland et journal du [protocole Wayland](https://wayland.freedesktop.org/docs/html/apa.html). Deux DoDragDrop et deux QueryGetData positifs, aucun XdndEnter côté Wine ni wl_data_device.enter ou drop côté GTK, aucun fichier reçu.

Lors du second geste, la fenêtre 8192 × 8192 observée pour le relais XDND est InputOnly et IsUnMapped. Le parcours find_xdnd_target_at ne considère que les fenêtres InputOutput visibles. Dans la source Debian Weston 14.0.2 xwayland/dnd.c, le relais est créé InputOnly et data_source_send demande UTF8_STRING. Ces observations orientent le prochain diagnostic. Elles ne démontrent pas qu'un simple changement du filtre Wine suffirait. Prévoir un témoin X11 Linux vers GTK Wayland et un autre compositeur avant de modifier le routage. Aucun essai sur le pilote Wayland natif de Wine ou sur une souris et un écran physiques.

## Temps du contrôle de destination

Trois balayages synthétiques Xvfb par moteur, sonde D sur F2, contrôle complet des cibles positives, deux moteurs actifs en parallèle. Les mesures ne représentent pas la durée d'une copie. Le correctif 0007 de D est conservé. Pas de nouvelle optimisation attribuée à F.

| Moteur | Appels | Médiane | P95 |
|---|---:|---:|---:|
| Wine 11.0 | 482 | 0,216 ms | 0,946 ms |
| Wine 12.0-rc3 | 483 | 0,226 ms | 0,942 ms |

## Relecture et reproduction

Depuis ce dossier, sur le poste du laboratoire, utiliser les deux commandes suivantes.

```powershell
python verify.py D:/ArchiOS/r23-build
python measure.py D:/ArchiOS/r23-build
```

Les JSON par moteur reprennent événements, empreintes et résultats. [Mesures](measurements.json). Les traces brutes sont dans les dossiers 11 et 12 sous test-f0-way-stock, test-f1-way-stock, test-f2-way-stock, les variantes -edge et test-fprobe-stock. Le cas natif est dans F/nativeF.

- Sur copies jetables C1 c1d appliquer 0006 et 0007 de D, 0008 de E, puis 0009 et 0010 du moteur correspondant avec patch --fuzz=0 -p1. Les cinq patchs ont été réappliqués sur les deux bases et les sources comparées. Compiler ole32.dll et winex11.so en forçant la prise en compte de ole2.c, event.c et window.c avec make -W. Conserver user32.dll et win32u.so compatibles. Les scripts generate.py et guard.py servent à régénérer les diffs depuis le laboratoire local.
- Reprendre le banc E et ses scripts C1/D, créer /tmp/modules/VERSION/VARIANTE avec les quatre modules et sha256. Sous l'utilisateur 10001 avec l'environnement E lancer bash run.sh 11 f2-way-stock ou bash edge.sh 11 f2-way-stock-edge, puis l'équivalent 12. Copier edge.py dans /tmp/zipcase. Utiliser les noms de session une seule fois. Collecter chaque série avec bash /tmp/c1collect.sh stop dans l'environnement RUN correspondant et arrêter le Weston du banc. probe.sh utilise la sonde fast de D dans window.c et sweep.py. native.sh consigne les gestes du banc spécifique de E avec positions fixes et préfixe cloné, sans prétendre constituer un lanceur portable.
- Les sources de compilation c1d ont été restaurées et les quatre modules D1 d'origine rétablis dans les deux préfixes de test. Les conteneurs sont arrêtés. Aucun correctif publié ni intégré définitivement.
