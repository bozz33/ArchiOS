# R2.3 — Essais X11 des correctifs 0004 et 0002

**29 décembre 2026 UTC.** Les deux défauts de R2.2 ont disparu dans les scénarios ciblés avec les deux correctifs actifs. Le dépôt sortant vers Linux reste indisponible. La série expérimentale n'est pas intégrée dans ArchiOS.

La [campagne suivante R2.3-C](C1/README.md) teste le producteur sortant avec 0001 à 0005.

## Résultats croisés

Même constat sur Wine 11.0 et 12.0-rc3, 7-Zip 26.02 x64. Une exécution de chaque geste par configuration et par moteur. Les chiffres des deux premières colonnes comptent les appels IDataObject_GetData_Proxy du 7zFM recouvert par une application Linux.

| Configuration | PCManFM | Xfe | Échap dans le ZIP | Entrée dans le ZIP | Dossier et OLE visibles | Preuves |
|---|---:|---:|---|---|---|---|
| Binaires d'origine | 4 | 4 | Bloqué | Non rejoué | OK | [11](evidence/11-stock.json) · [12](evidence/12-stock.json) |
| Témoin recompilé | 4 | 4 | Bloqué | Non rejoué | OK | [11](evidence/11-base.json) · [12](evidence/12-base.json) |
| 0004 seul | 0 | 0 | Bloqué | Non rejoué | OK | [11](evidence/11-safety.json) · [12](evidence/12-safety.json) |
| 0002 seul | 4 | 4 | Annulé | Ajouté | OK | [11](evidence/11-inbound.json) · [12](evidence/12-inbound.json) |
| 0002 et 0004 | 0 | 0 | Annulé | Ajouté | OK | [11](evidence/11-both.json) · [12](evidence/12-both.json) |

54 observations au total, dont 12 gestes pour la paire de correctifs. Le vérificateur attend explicitement certains échecs des témoins.

- **Sortie** — DoDragDrop présent sur chaque geste. Avec 0004, disparition des appels de données et du dialogue d'archivage de la cible masquée. Aucun fichier reçu par PCManFM ou Xfe. Quand la deuxième fenêtre 7zFM est visible, elle reçoit encore les données et crée alpha.7z. Le contenu extrait est identique à la source.
- **Entrée** — sans 0002, le dialogue reste ouvert deux secondes après Échap. La sonde IDCANCEL de R2.2 intervient alors pour le fermer. Avec 0002, Échap suffit, le ZIP conserve son empreinte et le refus est transmis. Sur un second geste, Entrée confirme et les deux membres sont vérifiés. Les traces avant réponse montrent XdndDrop sans XdndFinished. Les suivis montrent la réponse finale et le bon indicateur d'acceptation. L'ajout vers un dossier ouvert crée toujours input.7z avec le bon contenu.
- **Fichiers synthétiques** — les essais combinés distinguent alpha.txt (13 octets) et input.txt (26 octets) pour détecter les substitutions. Les autres essais reprennent les deux noms de R2.2 avec un contenu identique. Les sources sont contrôlées en fin de campagne.

### Captures

| Moteur | Destination masquée avant / après | Dialogue avant / après | ZIP final |
|---|---|---|---|
| 11.0 | [Avant](evidence/11-base-overlay.png) · [Après](evidence/11-both-overlay.png) | [Avant](evidence/11-base-modal.png) · [Après](evidence/11-both-modal.png) | [Deux membres](evidence/11-result.png) |
| 12.0-rc3 | [Avant](evidence/12-base-overlay.png) · [Après](evidence/12-both-overlay.png) | [Avant](evidence/12-base-modal.png) · [Après](evidence/12-both-modal.png) | [Deux membres](evidence/12-result.png) |

## Périmètre de compilation

Huit compilations ciblées, quatre par version. Le banc recharge les trois modules win32u.so, winex11.so et ole32.dll dans des copies privées des distributions WineHQ correspondantes. Les autres composants restent ceux de WineHQ. L'interface privée de 0004 exige que les modules restent groupés. Aucun déploiement système. Les cartes mémoire de 7zFM servent à identifier les fichiers chargés avant de comparer leurs SHA-256 aux produits de compilation.

- Sources [Wine 11.0](https://github.com/wine-mirror/wine/tree/wine-11.0) et [Wine 12.0-rc3](https://github.com/wine-mirror/wine/tree/wine-12.0-rc3), archives GitHub codeload. [Empreintes](evidence/inputs.sha). Les 13 fichiers de l'audit ont été contrôlés sur chaque version et vérifiés à nouveau après retrait des correctifs.
- Debian 13 x86-64, GCC 14.2, MinGW-w64 GCC 14 POSIX. [Compilation](build.sh) dans wce23 avec les sources extraites dans /s11 et /s12, les variantes sous /patch et des dossiers de construction neufs /b11 et /b12. Appeler bash /build.sh 11 puis bash /build.sh 12. Le script réutilise les sorties marquées done. Utiliser un conteneur neuf après tout changement.
- [Session](session.sh), [campagne](campaign.sh), [gestes](replay.py) et [collecte](collect.sh) dans le laboratoire R2.2, Xvfb 1300 × 820, Openbox, PCManFM sous xtrace et Xfe. Dossiers /tmp/wce23/V/wine et prefix copiés une fois pour chaque version V. Les configurations successives partagent cette copie de préfixe avec arrêt du serveur entre deux séries, mais chaque série dispose de fichiers et journaux neufs. Les originaux sont préservés. Les essais stock ont été pilotés séparément avec les mêmes gestes.
- Pour rejouer dans un laboratoire réinitialisé, placer les modules et leur fichier sha256 dans /tmp/modules/V/M, les scripts shell dans /tmp et replay.py dans /tmp/zipcase à côté de drag.py et des PE de R2.2. Créer le marqueur ready dans le dossier V une fois les copies terminées. Sous le compte de test 10001, lancer bash /tmp/campaign.sh V M avec M parmi base, safety, inbound et both. Arrêter chaque session par collect.sh stop avec ses variables de session. Les dossiers de résultats sont exclusifs. Ce banc dépend des outils et chemins privés du laboratoire.
- Les résultats bruts et les binaires sont dans D:/ArchiOS/r23-build, par version, avec les journaux de compilation dans buildlogs. Pour relire les preuves locales et régénérer les extraits depuis ce dossier de recherche, lancer `python verify_builds.py D:/ArchiOS/r23-build`. Le contrôle ne rejoue aucun geste.

## Limites et suite

Ces résultats ne couvrent ni XWayland, ni Wayland natif, ni la fermeture prématurée d'une source ou d'une cible, ni les dépôts concurrents. Un BadWindow X_QueryTree apparaît dans le journal d'automatisation du témoin WineHQ 12 lors de la disparition d'une fenêtre. Le fichier extrait a été vérifié. Ce signal n'est pas une validation des gardes BadWindow. Des avertissements de compilation concernent notamment les outils Wine et ntdll. Le banc n'évalue ni son, ni traduction, ni Vulkan, ni pilotes USB ou Bluetooth.

Conserver ces variantes comme candidates. Tester ensuite destruction, concurrence, fenêtres non rectangulaires, DPI, coût de XSync et XWayland avant intégration. Le producteur XDND sortant, les patchs 0001 et 0003 et la régression complète R2.1 restent hors de cette campagne.
