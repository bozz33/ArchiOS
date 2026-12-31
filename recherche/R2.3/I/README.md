# R2.3-I — 7zFM vers PCManFM Wayland sous Mutter

Sur Wine 11.0 et 12.0-rc3 avec le pilote X11, le prototype 0014 a permis deux copies du membre ZIP vers un PCManFM d’origine, une par moteur. La cible est un client GTK Wayland natif, le compositeur Mutter 48.7 est imbriqué sur Xvfb et les gestes sont synthétiques. Le prototype reste réservé au laboratoire.

## Comparaison avec H

| Étape | Fichier physique | Membre ZIP sous H2 | Membre ZIP sous I1 |
|---|---|---|---|
| Admission OLE | Métadonnées physiques | Propriété anticipée exclue par 0012 | Titre WCE issu de la sélection unique et QueryGetData CF_HDROP positif |
| Entrée | URI physique | Pas de relais observé | TARGETS puis XdndEnter et offre text/uri-list |
| Survol | Lecture du chemin physique | Aucune demande URI | Demande URI, chemin privé sans fichier puis XdndStatus accepté |
| Relâchement | Données disponibles | Aucun dépôt | Une lecture CF_HDROP, copie réservée puis XdndDrop |
| Fin | Copie | Aucune copie | XdndFinished accepté, fin Wayland et contenu vérifié |

Le garde de 0012 excluait la prise précoce de XdndSelection pour les éléments virtuels. Sans cette étape le relais InputOnly de Mutter ne devenait pas visible dans les essais H. Par ailleurs libfm demande les URI au survol. Le prototype sépare l’annonce du nom et la disponibilité du contenu. Il exploite les métadonnées 7-Zip 26.02 de F et la génération par offre de H. Le [contrat QueryGetData](https://learn.microsoft.com/en-us/windows/win32/api/objidl/nf-objidl-idataobject-querygetdata) permet d’interroger le format. L’extraction a lieu après DRAGDROP_S_DROP côté OLE et avant l’envoi du [message XDND de dépôt](https://www.freedesktop.org/wiki/Specifications/XDND/). Cette stratégie est spécifique aux cibles tolérant une URI dont le fichier n’existe pas encore. Voir aussi les [offres de données Wayland](https://wayland.freedesktop.org/docs/html/apa.html#protocol-spec-wl_data_offer).

## Qualification

- PCManFM système, cible fraîche, ZIP direct **2/2**.
- PCManFM avec libfm H, ZIP annulé puis rejoué avec 1,5 s de pause supplémentaire **2/2**. Les deux annulations ne déclenchent aucune lecture CF_HDROP.
- Essai supplémentaire Wine 11 sans cette pause **0/1**. Après Échap, le geste suivant prend la sélection et reçoit TARGETS, puis aucune entrée XDND. Le répertoire reste vide. La temporisation du banc n’est pas intégrée au moteur. Un essai ne suffit pas à isoler la cause.
- Fichiers physiques avec libfm H, huit copies dont quatre reprises et quatre annulations. Avec libfm système, deux annulations et deux refus préventifs de beta après annulation de alpha. Aucune substitution constatée.

Le membre alpha.txt de 21 octets est comparé directement au ZIP, indépendamment du fichier physique homonyme de 13 octets. SHA-256 du membre reçu dans les quatre copies `5cc95f3aca6772dd3fff588b5e0ede27225c53a70e1a377194f2a67dac0843c0`. Les empreintes des modules chargés et des traces sont dans [verified.json](verified.json). Le vérificateur vérifie les jalons instrumentés et les événements observés. Les réponses de statut attestent indirectement du survol. Les captures ne constituent pas une trace exhaustive des paquets X11.

## Rejouer dans le laboratoire isolé

1. Partir de [H2](../H/README.md). Appliquer 0014-11.patch ou 0014-12.patch avec patch -p1 --fuzz=0. Les deux réapplications ont produit les mêmes fichiers que ceux compilés. Le script generate.py prend le dossier de compilation en argument et consomme G/safe*-ole2.c et H/*-event.c.
2. Reconstruire ole32.dll et winex11.so en forçant la recompilation de ole2.c, event.c et window.c comme sous H. Garder user32.dll et win32u.so de la série précédente. Placer les quatre modules et le manifeste sha256 dans /tmp/modules/VERSION/i1.
3. Reprendre le banc H sous /tmp/wce23/11/mutterI avec WAYLAND_DISPLAY=wce-i, DISPLAY=:120 et ici XWayland :2. Depuis I, lancer `python prepare.py 2 DOSSIER_EXISTANT`. Placer les scripts i*.sh produits dans /tmp et reap.py sous /tmp/ireap.py. Conserver /tmp/gowner.py. Les coordonnées sont propres à ce banc. Ne pas utiliser de préfixe personnel.
4. Dans RUN avec le même environnement que H, exécuter `bash /tmp/imatrix.sh stock-i1-11-zip`, puis `python3 /tmp/ireap.py stock-i1-11-zip/data`. Répéter pour stock et fixed, versions 11 et 12, types zip et pair. Le nettoyage ne concerne que zip. La première copie a été contrôlée et nettoyée manuellement par comparaison des trois contenus. Pour reproduire short-delay, rejouer fixed-i1-11-zip séparément sans la pause ajoutée dans isafe.sh. Conserver aussi les essais réussis si le défaut ne se reproduit pas.
5. Les données brutes locales sont sous D:/ArchiOS/r23-build/I/mutterI. `python verify.py D:/ArchiOS/r23-build` vérifie cette campagne précise, y compris le cas négatif.

## Limites avant intégration

WCE_LAB_STAGE active le prototype dans le banc. Un seul nom ASCII simple, fichier régulier jusqu’à 16 Mio. Les répertoires vides sont retirés à l’annulation. Une copie publiée reste disponible après XdndFinished car la cible peut encore lire. Le banc l’enlève après vérification. Le moteur seul ne récupère pas encore les copies abandonnées après incident. Il faut traiter les expirations, les destinations changeantes et les gestes rapprochés avant promotion. Les chemins Unicode virtuels, les sélections multiples, les autres compositeurs et la suite complète de régression restent à qualifier.
