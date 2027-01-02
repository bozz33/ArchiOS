# S0 — Compte utilisateur normal, bureau Plasma et 7-Zip depuis le menu

**Date :** 2027-01-02  
**Statut :** **PASS en VM UEFI QEMU/OVMF (TCG)** pour la connexion du compte normal
`archios` à Plasma Wayland, la vérification visuelle de `7zFM.exe` sous WCE/Wine 11 et le
lancement de 7-Zip depuis le menu Plasma. **Réserve :** l'entrée de menu et les droits du
store WCE ont été préparés manuellement en laboratoire (voir §4) ; le contrôleur WCE n'assure
pas encore cette intégration. **S0-05 reste partiel ; S0-09 et S0-10 restent ouverts.**

## 1. État de départ

VM Fedora Kinoite 45 sur le déploiement actif **45.20270102.0**
(`e59da33e6128463beaf4365940b02e2d2f5cb6a4d039633e6ed70b3545a26864`, noyau
`7.3.11-300.fc45.x86_64`, signature GPG valide), compte `archios` (UID 1000, groupe `wheel`,
créé par le kickstart), store WCE de laboratoire `/var/tmp/wce11/data` avec l'application
`7zip` (`7-Zip 26.02`, runtime `wine-11.0-x86_64`).

## 2. Initialisation du compte utilisateur normal

### Constat

Malgré le compte `archios` créé par le kickstart, le démarrage lançait encore le service
`plasma-setup.service` (conditionné à l'absence de `/etc/plasma-setup-done`). Son utilitaire
`plasma-setup-bootutil` configurait l'auto-connexion de l'utilisateur technique
`plasma-setup` (UID 967) ; la session graphique était donc une session de premier démarrage
`plasma-setup` et non le compte normal. La session `plasma-setup` avait été terminée et le
compte `archios` validé en console (`sudo` fonctionnel), mais pas encore connecté via l'écran
de connexion graphique.

### Correction de laboratoire

`/etc/plasma-setup-done` a été créé manuellement (racine) pour indiquer que
l'initialisation est terminée, puisque le compte existe déjà et a été provisionné par le
kickstart. Le compte n'a pas été recréé et aucun mot de passe n'a été modifié. La VM a
ensuite été redémarrée à froid.

### Vérification après redémarrage à froid

- L'écran de connexion **Plasma Login Manager** propose directement l'utilisateur `archios`
  (plus de session `plasma-setup` automatique), capture
  [08-plasmalogin-archios.png](evidence/S0/08-plasmalogin-archios.png).
- La saisie du mot de passe ouvre une session Plasma complète : fond d'écran, panneau
  inférieur, lanceur d'applications, Dolphin, Discover, Firefox, zone de notification,
  horloge ; capture [09-plasma-archios-desktop.png](evidence/S0/09-plasma-archios-desktop.png).
- Relevé dans la VM ([S0-vm-user-session-report.txt](evidence/S0/S0-vm-user-session-report.txt)) :
  `loginctl` session `archios`, `Seat=seat0`, `Service=plasmalogin`, `Desktop=KDE`,
  `Type=wayland`, `Active=yes`, `State=active` ; `/etc/plasma-setup-done` présent après
  redémarrage ; déploiement actif `45.20270102.0` inchangé.

**Limite :** l'assistant graphique de premier démarrage Plasma n'a pas été parcouru ; le
compte normal était déjà créé par le kickstart et l'étape a été franchie en posant le fichier
drapeau. Une image S1 devra provisionner ce drapeau (ou intégrer la création de compte)
proprement, puis rejouer le scénario sur VM vierge.

## 3. Vérification visuelle de `7zFM.exe`

Depuis la session graphique `archios`, l'application a été lancée via WCE en ligne de commande
(le store de laboratoire appartenait encore à `root`, d'où `sudo -E`) :

`/var/tmp/wce11/wce --data-dir /var/tmp/wce11/data run 7zip --exe "C:/Program Files/7-Zip/7zFM.exe"`

Résultat :

- la fenêtre **7-Zip** s'affiche réellement dans la session Plasma/Wayland (via XWayland
  `DISPLAY=:0`) : barre de menus `File Edit View Favorites Tools Help`, boutons
  `Add Extract Test Copy Move Delete Info`, arborescence `Computer / Documents / Network`,
  barre d'état `0 / 4 object(s) selected` ; capture
  [10-7zip-7zfm-window.png](evidence/S0/10-7zip-7zfm-window.png) ;
- l'ouverture a pris environ une minute en TCG (comme les lancements précédents) ;
- Wine 11 émet des avertissements attendus pour ce runtime minimal (`PlugPlay` et service
  `winebth` non démarrés, Vulkan absent) ; ils n'empêchent pas l'affichage ni l'utilisation
  de la fenêtre ;
- fermeture par `Alt+F4` : le processus WCE se termine, le journal contient
  `run.finish` avec `exit_code: 0`, et l'invite du terminal revient.

## 4. Lancement depuis le menu Plasma

Le contrôleur WCE ne fournit pas encore d'intégration au menu Plasma. Pour qualifier le
scénario, une entrée de laboratoire a été créée pour `archios` :

- fichier `~/.local/share/applications/wce-7zip.desktop`, archivé dans
  [S0-wce-7zip.desktop](evidence/S0/S0-wce-7zip.desktop) :
  `Exec=/var/tmp/wce11/wce --data-dir /var/tmp/wce11/data run 7zip --exe "C:/Program Files/7-Zip/7zFM.exe"` ;
- le store de laboratoire `/var/tmp/wce11/data` a été attribué à `archios:archios`
  (`S0-wce-menu-setup.sh`) pour permettre le lancement sans `sudo` ; les fichiers du runtime,
  du préfixe et les empreintes SHA-256 n'ont pas été modifiés.

Scénario exécuté dans Kicker (lanceur d'applications Plasma) :

1. ouverture du lanceur, recherche `7-Zip` → résultat **« 7-Zip (WCE) — 7-Zip File Manager via
   WCE Wine runtime »** ([11-plasma-menu-wce-7zip.png](evidence/S0/11-plasma-menu-wce-7zip.png)) ;
2. activation de l'entrée → la fenêtre **7-Zip** s'ouvre et son icône apparaît dans la barre
   des tâches ([12-7zip-menu-launched.png](evidence/S0/12-7zip-menu-launched.png)) ;
3. fermeture : `run.finish` `exit_code: 0` dans le journal WCE, aucun processus résiduel.

**Limite :** l'entrée `.desktop` et le changement de propriétaire du store sont des artefacts
de laboratoire, pas une fonctionnalité livrée. L'intégration menu (génération d'entrée,
icône, désinstallation, permissions multi-utilisateur) relève de S1 / d'une tranche WCE
ultérieure. Ce test démontre que le lancement depuis Plasma est faisable avec le runtime et
le contrôleur actuels.

## 5. Limites et points restant ouverts

- **S0-05 partiel** : audio, clavier AZERTY, HiDPI et périphériques non testés.
- **S0-09** : `/dev/ntsync` absent, pas de GPU/Vulkan exposé (VGA QEMU std, TCG) ; Wine
  signale l'absence de Vulkan.
- **S0-10** : aucun test négatif de confinement/permissions/journalisation.
- **Banc QEMU/TCG** : le redémarrage à chaud (`system_reset`) est resté bloqué au chargement
  GRUB dans cette configuration ; un arrêt/relance à froid a été utilisé. Les captures et
  l'affichage sont lents, certaines premières frappes QMP sont perdues, et les basculements
  de console virtuelle avec KWin en rendu logiciel peuvent perturber la sortie DRM. Ces
  points sont des limites du banc de test, pas des fonctionnalités ArchiOS.
- **Non testé** : Secure Boot, matériel physique, audio, impression, multi-écran ; aucune ISO
  ArchiOS S1 propre.

## 6. Preuves dans le dépôt

- [S0-vm-user-session-report.txt](evidence/S0/S0-vm-user-session-report.txt) — rapport généré
  dans la VM : déploiements, `/etc/plasma-setup-done`, sessions `loginctl`, entrée `.desktop`,
  journal WCE ;
- [08-plasmalogin-archios.png](evidence/S0/08-plasmalogin-archios.png) — écran de connexion
  Plasma proposant `archios` ;
- [09-plasma-archios-desktop.png](evidence/S0/09-plasma-archios-desktop.png) — bureau Plasma
  complet de `archios` ;
- [10-7zip-7zfm-window.png](evidence/S0/10-7zip-7zfm-window.png) — fenêtre `7zFM.exe` sous
  WCE/Wine 11 ;
- [11-plasma-menu-wce-7zip.png](evidence/S0/11-plasma-menu-wce-7zip.png) — résultat de
  recherche dans le lanceur Plasma ;
- [12-7zip-menu-launched.png](evidence/S0/12-7zip-menu-launched.png) — fenêtre 7-Zip ouverte
  depuis le menu, icône active dans la barre des tâches ;
- [S0-wce-7zip.desktop](evidence/S0/S0-wce-7zip.desktop) et
  [S0-wce-menu-setup.sh](evidence/S0/S0-wce-menu-setup.sh) — artefacts de laboratoire pour
  l'entrée de menu.
