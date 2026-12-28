# ArchiOS — WCE R0.7 : socle Linux, matériel, sécurité et mises à jour

**Date : 28 décembre 2026 (Abidjan).** Successeur R0.6. Recherche documentaire, audit de code ciblé et prototypes locaux. Aucun système ArchiOS installable, aucun changement noyau, aucune installation ou mise à jour de machine, aucun essai physique UEFI, Secure Boot, TPM, GPU ou Windows. Les décisions ci-dessous sont des recommandations réversibles, à ratifier après qualification.

## 1. Résumé décisionnel

1. **Conserver openKylin comme candidat historique, mais ne pas le choisir sur la seule promesse de compatibilité.** openKylin 3.0 SP1 est annoncé le 12 novembre 2026. La branche 3.0 annonce Linux 7.0. Elle ne démontre pas que le noyau de son image SP1 est configuré pour toutes nos fonctions. Son moteur KWRE, et non KARE, est la piste Windows. KARE cible la compatibilité entre environnements Linux. Le projet publie également une architecture immuable Panshi, Kaiming et des outils Wine.
2. **Fedora Kinoite 45 comme banc de référence d'ingénierie atomique**, en parallèle d'openKylin 3.0 SP1. KDE Plasma + rpm-ostree + mécanismes de mises à jour atomiques constituent un point de départ documenté. Comparer Ubuntu 26.04 LTS et Debian 13 comme références de maintenance et pilotes; Aeon et NixOS comme références alternatives de déploiement. Ne pas verrouiller une distribution avant un test physique comparatif. Si openKylin satisfait les gates, il reste éligible; si provenance, sécurité ou maintenance de KWRE sont insuffisantes, utiliser le Wine amont qualifié.
3. **Noyau Linux natif et non forké initialement.** Linux 6.18 LTS est un plancher de comparaison envisageable avec NTSYNC (ou rétroportage amont explicitement vérifié). Les versions 6.12, 6.6 et 7.0 n'impliquent pas à elles seules un jeu de fonctionnalités ou une durée de support. Conserver les correctifs de sécurité de la distribution et les pilotes signés. Aucun NT kernel ou WDDM chargé en ring 0.
4. **Séparation des cycles de version** : image système, runtime Wine/DXVK/VKD3D et profils d'applications. Un rollback système ne doit pas écraser les documents, configurations durables ou préfixes sans procédure de migration et de sauvegarde. Utiliser une transaction de déploiement amont, pas un gestionnaire de partitions maison dans le MVP.
5. **Sécurité réelle, pas illusion d'immuabilité.** Chaîne UEFI vérifiée, signatures du noyau/modules, intégrité de l'image, métadonnées anti-rejeu, isolation et permissions par application, chiffrement des données et récupération. Une racine en lecture seule n'est pas un sandbox, et une signature n'est pas un test de compatibilité.
6. **Mesures R0.7** : 41 fichiers récupérés sur 45 tentatives; 21 groupes de recherches statiques de présence de contrats/symboles trouvés. Banc Linux 6.18.64 : deux essais natifs réussis (filtre seccomp local et création d'un user namespace), deux observations Landlock bloquées (ABI et isolation de chemins). NTSYNC, IA32_EMULATION, DRM et EFI explicitement désactivés dans le fichier de configuration du banc. Le modèle de contrôle de mises à jour passe 27/27 tests synthétiques; pas d'écriture persistante, de signature vérifiée, d'installation ou de redémarrage réel.

## 2. Comparaison des bases et sélection des candidats

### 2.1 openKylin : approfondissement de Panshi

Les notes 2.0 SP2 (31 août 2025) décrivent un socle Linux 6.6 maintenu et un système immuable par défaut, une maintenance explicite autorisant l'installation de paquets et plusieurs noyaux, un runtime KARE 3.0 utilisant crun, et Kaiming en couches base/runtime/application utilisant aussi crun. L'article technique de 2024 attribue le socle immuable au SIG UpdateManager et à OSTree. Ces constats sont historiques; ne pas extrapoler les réglages de SP2 à 3.0 SP1. Les notes 3.0 mentionnent des changements de permissions Panshi et une voie de mise à jour apt. Il faut inspecter les partitions/montages, l'updater et ses transitions actuelles.

| Brique | Rôle documenté | Exploitation ArchiOS proposée |
|---|---|---|
| Panshi (Rock-Solid) | Architecture combinant immuabilité et couches de compatibilité | Étudier les contrats d'update, système de fichiers, migrations et mode maintenance |
| KARE | Environnements Linux de versions/distributions différentes au moyen de conteneurs | Runtime applicatif Linux versionné, pas un moteur d'ABI Windows |
| Kaiming | Packaging applicatif à couches; signature annoncée dans SP2 | Examiner format, manifeste, signature, dépendances et révocation; comparer Flatpak/OCI |
| KWRE (Kylin Wine Runtime Environment) | Environnement Wine et assistant Wine pour les applications Windows | Examiner l'amont Wine, patches, overrides, dépendances, licences et sécurité; comparer à notre WCE |
| KMRE | Runtime d'applications Android | Hors MVP Windows/Linux; ne pas ajouter d'obligation de VM |
| UKUI/wlcom | Bureau et compositeur | Candidat à évaluer pour Wayland, accessibilité, DPI, fenêtres, intégration, langue FR/EN |

Le dépôt [compat-winapp](https://gitee.com/openkylin/compat-winapp/releases) publie des versions de l'assistant et mentionne lancement EXE/MSI, intégration du gestionnaire de fichiers, conteneur par défaut et gestion d'installation. C'est un indicateur d'intégration, pas la preuve qu'une DLL/API manque ou est implémentée. L'article communautaire [KWRE/KARE/KMRE](https://www.openkylin.top/news/3726-cn.html) distingue explicitement ces environnements. L'[index de distribution 3.0](https://releases.openkylin.top/3.0/) liste des ISO x86_64 et fichiers de métadonnées SHA256SUMS/manifest.json; la récupération directe de SHA256SUMS via notre outil a échoué, aucune ISO téléchargée/validée. Le [Build Service](https://build.openkylin.top/openkylin/huanghe) expose une distribution 3.0. Il existe un [bulletin sécurité](https://www.openkylin.top/patch/), mais nous n'avons pas établi une échéance EOL garantie ni audité le délai de correction, les signatures de toutes les images, les sources de chaque binaire ou les droits de redistribution de KWRE.

Pour ouvrir l'admission en R1 : obtenir image x86_64 SP1 + somme et signature depuis un canal authentifié, vérifier la clé indépendante, geler branches de source, versions paquets, config noyau, politiques de signature, permissions Panshi et acquisition des sources correspondantes, vérifier compat-winapp et Wine réellement installés. Faire le test A/B avec Wine amont sur le même matériel; ne pas présumer que les composants d'un autre projet ont une licence uniforme.

### 2.2 Matrice comparative argumentée (pas un classement de performances)

| Base de comparaison | Modèle de déploiement | Maintenance documentée | Atout / coût pour ArchiOS | Statut |
|---|---|---|---|---|
| openKylin 3.0 SP1 | Panshi, KARE, Kaiming; mode exact actuel à mesurer | Bulletins publics et SP1; échéance support complet non établie | KWRE et intégration Windows déjà étudiées; audit provenance, internationalisation, politiques de sécurité et suivi amont à réaliser | Banc A |
| Fedora Kinoite 45 | KDE Plasma, RPM/OSTree et layering local; update au reboot, rollback | Site projet : ~13 mois par version, impose suivi des rebases | Référence image/rollback et bureau; charge de migration régulière, modules externes et GPU à qualifier | Banc B, recommandé comme référence d'ingénierie |
| Ubuntu 26.04 LTS | Ubuntu Desktop classique à paquets; un mode image devra être conçu/validé séparément | 26.04.1 publié en août 2026; support standard jusqu'en mai 2031 selon liste Ubuntu | Long horizon, HWE, matériels et pilotes; pas d'atomicité de l'ensemble du Desktop classique présumée | Référence maintenance/matériel |
| Debian 13 | Stable .deb; OSTree ou autre image possible mais à intégrer | 3 ans de support complet jusqu'à août 2028, LTS jusqu'à juin 2030 avec périmètre réduit; noyau 6.12 LTS de référence | Sobriété/stabilité et traçabilité; GPU/Wine récentes et NTSYNC nécessitent sélection de paquets/noyau | Référence maintenance |
| openSUSE Aeon | Système transactionnel (instantanés), mises à jour au reboot; environnement conteneurisé | Suivre canal et modèle exact, date de support non chiffrée ici | Référence ergonomie atomic desktop; coûts de portage RPM/Btrfs et politique de release | Étude comparative |
| NixOS | Configuration déclarative et générations bootables | Suivre canal/version, pas d'engagement chiffré ici | Reproductibilité de configuration; adaptation des runtimes Wine/ELF et packaging spécifique, données persistantes à gérer | Étude comparative |

Fedora n'est pas automatiquement plus rapide, openKylin n'est pas automatiquement moins sécurisé, Ubuntu/Debian ne garantissent pas une meilleure compatibilité de Wine. Il manque des mesures comparables de performance, consommation, support GPU, succès MSI/PE et incidents de mise à jour. La référence Fedora est choisie pour ses mécanismes publics de gestion atomique documentés, non pour la nationalité d'une distribution. Éviter la création prématurée d'une distribution autonome à maintenir à partir de zéro.

Proposition R1-A : qualifier A et B sur la même machine physique et les mêmes binaires PE. Ubuntu LTS comme témoin matériel si un des candidats échoue (par exemple pilote Wi-Fi/GPU). Aucun choix final de base tant que les gates H01–H16 ne sont pas documentées. Si les deux échouent, étudier un socle LTS et un backend image adapté; ne pas désactiver une protection pour faire passer un candidat.

## 3. Noyau et chaîne matérielle

### 3.1 Version versus configuration

Au 28/12/2026, kernel.org indique 6.18 et 6.12 longterm jusqu'à décembre 2028, 6.6 jusqu'à décembre 2027 (prévisions révisables; distribution et amont ont des cycles différents). v6.18 source est utilisé pour cet audit, pas le dernier patch de sécurité. Choisir le noyau maintenu de la distribution, épingler son identité avec configuration, modules, firmware, patches, ABI interne et signature. Tester une version plus récente dans un canal candidat. Ne jamais conserver le v6.18.0 d'audit comme version vulnérable figée de production.

| Capacité | Contrat de qualification | Remarque |
|---|---|---|
| NTSYNC | CONFIG_NTSYNC, création et autorisation /dev/ntsync, ioctl et tests de R0.3; repli WineServer | Noyau 6.18 ne garantit pas la présence du driver |
| x86-64, PE32 et WoW64 | CPU, mode d'exécution, Wine build, ABI 32/64, jeux de tests R0.4 | IA32_EMULATION concerne les programmes Linux IA32; tester indépendamment les PE32 new WoW64, qui ne nécessitent pas indistinctement toute la pile Unix 32-bit. Ne pas activer les anciennes voies sans besoin mesuré |
| GPU | DRM/KMS, render nodes, modeset, firmware et ICD réels | voir R0.6; vérifier Vulkan capabilities, non simplement le loader |
| Pilotes propriétaires | modules signés, compatibilité kernel/driver/firmware, droits de distribution | Si signature/driver indisponible, déclarer profil non pris en charge; pas de désactivation automatique de Secure Boot |
| LSM | AppArmor ou SELinux suivant distribution; Landlock en couche additive si ABI réelle | Une option compilée ne prouve pas activation/politique effective |
| Processus | namespaces, cgroup v2, seccomp, no_new_privs, limites mémoire/CPU/PID | Les GPU/audio et bus de session sont des frontières distinctes |
| Stockage | ext4/Btrfs selon backend, ESP, chiffrement LUKS2, intégrité éventuelle dm-verity/fs-verity | tester durable rename/fsync, disk-full, état après coupure, suspend/resume |
| TPM/UEFI | mode UEFI, Secure Boot, état de la chaîne, TPM2, récupération offline | TPM seul ne prouve pas un démarrage authentifié |

Lecture de v6.18 : drivers/misc/Kconfig L530 configure NTSYNC, driver ntsync.c L1199–1210 définit opérations du device. arch/x86/Kconfig L3120 configure IA32_EMULATION. Le support seccomp est contrôlé séparément; kernel/seccomp.c L687–692 impose privilège du namespace ou no_new_privs pour le filtre. security/landlock/syscalls.c L213 traite requête de version, L478–495 restriction et contrôle no_new_privs; le header UAPI expose des droits successivement ajoutés. Les droits réellement manipulés dépendent de l'ABI et non des en-têtes de compilation seuls. Aucune mesure de débit, latence noyau ou compatibilité PE32 ne découle de ces lectures.

### 3.2 Matériel prioritaire

- Machines x86-64 réelles Intel et AMD avec iGPU, GPU AMD dédié, GPU NVIDIA supporté, divers Wi-Fi/Bluetooth, NVMe/SATA, écran externe et multi-moniteur; inclure un portable à deux GPU. Évaluer les générations réellement représentées.
- Tester UEFI/GPT, installation propre sur disque de test (jamais disque de production sans consentement sauvegarde et restauration), clavier/touchpad/IME et AZERTY, Ethernet, Wi-Fi, audio entrée/sortie, caméra, Bluetooth, veille/réveil, batterie, impression, écran externe, USB et GPU.
- Inventaire non secret : modèle CPU/GPU, IDs PCI de matériel, noyau/config, versions firmware et pilote, exposition API, budgets RAM/VRAM, résolution; omettre numéro de série, MAC, TPM secrets, clés privées et noms d'utilisateur.
- Firmware via fwupd/LVFS si modèle pris en charge, après qualification et consentement; un microcode/firmware ne se restaure pas automatiquement avec une racine système. Ne pas confondre rollback OS et rollback firmware.

## 4. Architecture système proposée : trois unités transactionnelles

```
UEFI -> chargeur vérifié -> noyau + initramfs vérifiés -> deployment système
                                                  |
               couche système versionnée (lecture seule par défaut)
             Linux, pilotes, desktop Wayland, services, portails
                              |
                 WCE Controller (Rust proposé)
       +----------------------+-----------------------+
       | runtime catalogue    | profile manager       |
       | Wine + DXVK + VKD3D  | prefix, ACL, sandbox  |
       +----------------------+-----------------------+
                  runtime immuable par digest
                              |
              état applicatif durable / documents
             sauvegarde et migration indépendantes
```

1. **Système** : image/déploiement signé, boot entry, noyau/initramfs et pilotes liés. Déploiements courant et précédent conservés; staging et activation au reboot. Backend initial recommandé OSTree/rpm-ostree dans le banc B; Panshi audité pour A. Bootc (image OCI) à étudier : son backend et sa vérification doivent être activés et prouvés, pas présumés.
2. **Runtime WCE** : versions Wine et DLL PE, composants Linux utilisateurs, GPU ABI/ICD et bridges qualifiés ensemble, installés hors /usr système en content-addressed store; digest et provenance. Les applications ne modifient pas les runtimes. Aucun téléchargement automatique de DLL d'origines inconnues. Les drivers utilisant le noyau restent natifs et signés dans le deployment système.
3. **Profils, état et données** : préfixes Wine par application/groupe de confiance explicitement autorisé; configuration/DB/objets de registre, manifestes, caches et documents sous frontières distinctes. /var et /home persistent; /etc peut être fusionné ou revenir selon le backend et doit être testé. Configurations du service WCE versionnées; pas de suppression arbitraire de données au rollback. Snapshot d'un préfixe seulement après arrêt cohérent de ses processus et flush; document externe sauvegardé indépendamment.

OSTree v2025.1 docs/atomic-upgrades.md L15–16 et L102–117 décrivent transition des listes de déploiements; src/libostree/ostree-sysroot-deploy.c L2228–2241 renomme loader puis fsync du répertoire boot. C'est l'indication d'un mécanisme concret de durabilité, non une certification contre tous scénarios électriques et matériels. bootc documente que le rollback change le déploiement actif et peut revenir sur son /etc, tandis que les données partagées ne sont pas magiquement restaurées. Un agent de mise à jour automatique pourrait re-sélectionner une version rejetée; verrouiller le canal/quarantaine. NixOS générations et Btrfs snapshots sont alternatives différentes. Ne pas superposer trois backends transactionnels sans contrat explicite. Le moteur WCE doit exposer une interface backend, et le choix du backend système ne doit pas contraindre l'ABI Windows.

## 5. Démarrage, intégrité, chiffrement et récupération

Secure Boot établit une chaîne de vérification (clé approuvée par le firmware, chargeur puis image noyau authentifiée). Measured Boot inscrit des mesures dans les PCR du TPM; ne bloque pas seul l'exécution d'un composant altéré. Exemple Ubuntu documenté : shim/GRUB vérifient le noyau signé mais son initramfs généré localement peut ne pas être signé; ne pas affirmer que toute la racine est authentifiée par Secure Boot. UKI (Unified Kernel Image) signée, comprenant notamment noyau et initramfs : piste de chaîne plus cohérente, à intégrer seulement après audit de compatibilité chargeur/firmware. Garder le schéma de confiance de la distribution tant qu'une chaîne ArchiOS propre n'est pas prête. Aucun déploiement custom présenté comme reconnu par l'autorité UEFI sans signatures et procédure nécessaires; enrollment de clés de laboratoire sur matériel dédié, pas de modification automatique des clés de l'utilisateur.

- Signature modules : v6.18 kernel/module/Kconfig L273 et kernel/module/signing.c L22–37,64,119 montrent enforcement et vérification PKCS#7. Restreindre qui signe et charge les modules; si MOK/clé locale requis, enrôlement explicite et procédure auditée. Une image NVIDIA/DKMS ou autre module externe est candidate seulement si versions et signature qualifiées. Ne pas réutiliser n'importe quel certificat de test.
- Intégrité racine : dm-verity vérifie les blocs d'un volume lecture seule; root hash doit être authentifié (v6.18 drivers/md/dm-verity-target.c L1465 traite vérification du root hash dans le chemin prévu). fs-verity vérifie la structure de Merkle d'un fichier (fs/verity/enable.c L67,248) et doit être associé à un digest authentifié. Ne pas considérer un simple checksum téléchargé du même miroir comme une preuve de provenance. OSTree/composefs/bootc doivent être configurés avec politique signature/verification réelle; la documentation bootc explique que l'activation fs-verity seule ne valide pas nécessairement le digest de l'image composefs.
- Confidentialité : LUKS2 pour partitions données et préfixes, selon architecture; passphrase et clé de secours offline. TPM2 éventuellement scelle au contexte de démarrage, avec politique de mise à jour/récupération validée et option de PIN selon menace. Nul secret en clair dans ESP, journal d'update, SBOM ou rapport.
- Récupération par image de secours authentifiée indépendante, menu permettant de choisir last-known-good autorisé; sauvegarde externe vérifiée, test de restauration. Rotation/révocation Secure Boot, TPM PCR et clés de récupération font l'objet de tests distincts. Aucun contournement automatique de secure boot.

## 6. Mise à jour et sécurité d'approvisionnement

Plan de contrôle Rust à construire par étapes : wce-system-inventory, wce-update-orchestrator, wce-runtime-store, wce-profile-manager, wce-permission-broker, wce-health-agent, wce-recovery. Un service système minimal gère les opérations privilégiées via interface restreinte; le processus GUI et les applications ne possèdent pas d'accès root ou arbitraire aux paramètres boot. Code amont C/C++ conservé. Ne pas écrire de cryptographie propriétaire.

### 6.1 Confiance et admission

- Manifeste de release versionné : canal, architecture, séquence, digest de contenu, composants et versions, hash de configuration kernel, interfaces driver/runtime, schémas de données lisibles, taille, exigences disque, SBOM SPDX/CycloneDX, licences/provenance, date et métadonnées d'expiration, liste de révocation.
- Mettre en œuvre une chaîne amont mature (TUF en candidat pour catalogue WCE, signatures du backend OS conservées). La spécification TUF distingue trust root, rôles targets, snapshot et timestamp, seuils de signature et protection anti-rejeu/anti-freeze. Le trust root doit être préinstallé et mis à jour suivant règles de rotation; séparer clés offline et clés à visibilité limitée. TLS complémentaire, pas substitut à la signature. Mesurer l'état de fraîcheur et gérer l'horloge; si update non authentifiable, conserver l'actif admissible et informer, jamais installer à l'aveugle.
- Générer provenance et SBOM pour images/runtimes, audit CVE (distrib/vendor + composants), contrôle transitif des licences et source correspondante; construire en CI isolée, signatures hors du processus build non fiable. Éviter toutes dépendances fournies par une app qui prétend être administrateur.
- Canaux stable/candidat/expérimental : paquets épinglés, promotion par preuve et consentement des canaux opt-in, rollback local distinct du rejeu réseau. Un digest de version refusée est mis en quarantaine. Une révocation de sécurité interdit le rollback vers une version non admissible : utiliser une image de récupération sûre si aucun chemin ne subsiste. Ne pas dégrader un actif sain seulement parce que son rollback est interdit.

### 6.2 Transaction et gates

```
stable -> verifier provenance, metadata et digest -> preflight espace/schema
       -> staged (actif inchangé) -> reboot candidat (compteur durabilisé)
       -> trial -> contrôles d'intégrité + données + desktop + WCE
                    | succès : bless -> stable avec précédent admissible
                    | échec : rollback connu et quarantaine
                    | aucune version admissible : recovery authentifiée
```

systemd v259 docs/AUTOMATIC_BOOT_ASSESSMENT.md décrit compteur d'essais et boot-complete.target; src/boot/boot.c L1176–1195 parse les compteurs; units/systemd-bless-boot.service.in L14–22 dépend de boot-complete et indique bless good. Ce chemin est candidat pour un futur backend compatible BLS, pas présumé actif avec tous les chargeurs de la distribution. Tester la persistance compteur **avant** transfert du boot, coupure pendant staging, redémarrage en trial sans preuve, délai de santé borné, sortie écran et WCE smoke, absence de boucles, verrouillage d'un seul transactionnaire, validité de la preuve de santé de ce boot, réconciliation après crash. Ne pas lancer toutes les applications humaines pour valider un boot; petits binaires de recette locaux, opt-in pour tests métiers. En particulier aucune dépendance d'un service cloud pour considérer un boot sain.

Migration : pendant trial, n'autoriser que changements rétrocompatibles ou garder copie durable cohérente. Un changement de format destructif doit être une opération séparée après sauvegarde et validation explicite; le rollback système ne répare ni documents écrasés ni DB migrées irréversiblement. Mesurer espace libre pour deux déploiements et caches, taille de téléchargement et fonctionnement hors ligne; ne pas annoncer de ratio avant données réelles.

## 7. Isolation par application, périphériques et desktop

Modèle de menace : exécutable et installateur Windows non fiables, ransomware, DLL side-loading, accès sauvage aux fichiers/clipboard, altération de runtime, escalade via broker/portails, GPU/driver vulnérable, supply chain, update interrompue et version ancienne malveillante. Wine fournit des contrats Windows, **ne constitue pas une sandbox**. Un programme Windows doit rester utilisateur Linux non privilégié, même s'il simule un administrateur du préfixe. WineServer doit être cloisonné par groupe de confiance; pas de partage accidentel de sockets, prefix ou identifiants entre groupes.

- Environnement rootless, espaces de noms mount/PID/IPC/user selon qualification (sans VM), no_new_privs, drop capacités, seccomp allowlist testée pour Wine/WoW64 (ABI/seccomp arch et appels x86 compat à traiter), LSM de distribution et Landlock additive. Ne pas attribuer les privilèges de namespace au processus hôte; désactiver namespace feature si politique host l'exige plutôt que l'ouvrir globalement; arrêter admission si mécanisme de sécurité indispensable indisponible.
- Bubblewrap v0.11.0 README L53–71 précise qu'il construit des environnements, sans politique universelle de sécurité. Utiliser filesystem minimal, runtime monté RO, prefix RW, espace temporaire dédié, réseau désactivé par défaut sauf nécessité profilée, accès à des fichiers accordés via broker ou portail, pas de montage maison complet du domicile. Configurations communes chiffrées et droits minimum. Retester Wine server, futex/NTSYNC et périphériques. Une création de namespace réussie ne valide aucun confinement complet.
- XDG portals 1.20.0 FileChooser.xml L153,243; ScreenCast.xml L67,150 et streams PipeWire L184. Pour accès à un fichier, capture, caméra, micro, imprimante, notifications, URL ou clipboard, interposer permission adaptée au comportement Windows. Les portails ne couvrent pas automatiquement chaque API Windows ni chaque application. Pour les logiciels sans sélecteur natif compatible, dossier import/export désigné et mapping contrôlé avec consentement. Pas de partage D-Bus de session entier, agent SSH, sockets root, token cloud, clés de signature ou /dev en entier.
- Wayland prioritaire; XWayland/X11 en profil isolé et explicitement identifié (X11 risque d'accès entre clients du même display). Audio PipeWire par permissions; GPU via render node et ACL minimales, sans exposer les devices modeset non nécessaires. Le noyau/driver partagé reste partie du périmètre de confiance; il est impossible de promettre l'isolation parfaite sans qualification.
- Cartographier les demandes de drivers Windows, certificats, services, DRM, anti-triche, extensions shell, hooks et tâches automatiques. Bloquer opérations non prises en charge ou abusives, sans contournement. Autorisations réseau par application, diagnostics locaux expurgés, télémétrie désactivée par défaut; services AI facultatifs non requis pour le démarrage ou le moteur. Profil de compatibilité relâché exceptionnel ne peut pas désactiver les invariants anti-exfiltration, élévation et signature. L'utilisateur choisit explicitement accès aux documents et périphériques.

## 8. Preuves expérimentales et reproduction

### 8.1 Audit statique

[inventaire des sources](source_inventory.json) : 45 tentatives, 41 récupérations (22 fichiers Linux v6.18, 6 systemd v259, 5 OSTree v2025.1, 2 Bubblewrap v0.11.0, 3 XDG portals 1.20.0, 2 bootc et 1 spécification TUF consultés sur branches par défaut). Quatre non-récupérations : le chemin systemd bless-boot.c, un chemin documentation OSTree, deux chemins documentation bootc; pas de conclusion d'absence de fonctionnalité. [21 recherches de présence](static_checks.json) enregistrent les chemins et lignes représentatives; les SHA de blob et liens sont dans l'inventaire. 21/21 trouvées; n'assimilent ni code compilé, ni test d'isolation, ni validation cryptographique. Les docs officielles web complètent l'interprétation de bootc et TUF. Aucun code tiers complet copié dans ArchiOS.

### 8.2 Sonde Linux native

C GCC 14.2.0, Linux 6.18.64 x86-64; Python 3.12.16. [Sonde C](WCE_R0.7_native_probe.c), [inventaire hôte](WCE_R0.7_host_inventory.py), [résultats](native_probe_results.json). Compiler dans un répertoire temporaire et exécuter comme utilisateur non privilégié, sans modification système :

```bash
tmp=$(mktemp -d)
gcc -std=c11 -Wall -Wextra -Werror -O2 WCE_R0.7_native_probe.c -o "$tmp/probe"
python3 WCE_R0.7_host_inventory.py --probe "$tmp/probe" > native_probe_results.local.json
rm -f "$tmp/probe"
rmdir "$tmp"
```

| Mesure | Observation |
|---|---|
| N01 Landlock ABI | syscall retourne -1, errno 38 (ENOSYS); config SECURITY_LANDLOCK=n : BLOQUÉ |
| N02 Restriction de chemins Landlock | Non exécutée car N01 bloquée; scénario parent/fils prévoyant deux fichiers synthétiques, pas de PASS |
| N03 seccomp | Getppid autorisé avant filtre; filtre local enfant renvoie EPERM sur getppid; getpid reste autorisé : PASS |
| N04 user namespace | unshare(CLONE_NEWUSER) retourne 0 dans enfant éphémère, aucun mount/mapping tenté : PASS |

Config extraite /proc/config.gz : NTSYNC=n, IA32_EMULATION=n, DRM=n, EFI=n, TCG_TPM=n, MODULES=n, LANDLOCK=n, FS_VERITY=n, SECCOMP=y, USER_NS=y, CGROUPS=y, SELINUX=y. Options dépendantes absentes notées unknown, pas fabriquées. Pas de /dev/ntsync, de render node DRM ni de TPM visibles, aucune EFI visible; état Secure Boot inconnu (pas "disabled" déduit). Cgroup v2 controllers et liste LSM non visibles. bwrap présent, bootc/ostree/rpm-ostree/Wine non trouvés dans PATH. Ce banc volontairement restreint ne représente pas openKylin ou Fedora. La sonde ne charge pas de modules, ne change pas boot/firmware, ne monte aucun filesystem et ne teste pas un runtime Wine. Le code de sortie 0 indique absence d'assertion d'échec ou erreur du test; deux capacités restent bloquées.

### 8.3 Modèle de transaction

[WCE_R0.7_update_model.py](WCE_R0.7_update_model.py) : automate purement mémoire, fixtures synthétiques et états immuables. SHA256 35fc61634ee8280d0251a90b45b159d51daacef5fe6cc9bd2736a6ce1ad1089f. Le test de 27 cas consigné dans [journal](update_model_validation.txt) couvre erreurs signature/hash/fraîcheur/canal **simulées**, rejouabilité des séquences, ressources espace, concurrence logique, schéma, compteur d'essais, rapport santé périmé/incohérent, refus de rollback révoqué, réutilisation de digest, quarantaine et préservation de l'actif. L'automate ne réalise aucune signature/hash réelle de payload (les flags simulent les résultats d'un vérificateur), ne lit aucune metadata TUF, ne persiste aucun état, n'exécute aucune opération boot/disque, ne synchronise aucun processus réel. Le hash de fixtures n'est pas une signature ni une preuve d'origine. Il teste des règles de décision; aucune garantie de crash-consistency.

```bash
python3 WCE_R0.7_update_model.py
```

## 9. Gates physiques R1-H et R1-U (non exécutées)

Chaque candidat doit être identifié par source/version, ISO/manifest authentifié, matériel, noyau/config, paquets et résultats reproductibles. Tester d'abord sur équipement dédié, sauvegardé, et sans modification de machine utilisateur existante. En aucune circonstance un essai bloqué n'est un PASS.

| ID | Recette | Critère d'acceptation |
|---|---|---|
| H01 | provenance image / signature / package sources / licences | identité, source et vérification attestées |
| H02 | démarrage UEFI/GPT, install/recovery | amorçage sain sans désactiver protection; échec explicite |
| H03 | Secure Boot, UKI/initramfs et signature modules | modifications non autorisées rejetées selon mode choisi |
| H04 | clé de secours et chiffrement / TPM optionnel | déverrouillage légitime et restauration après rotation |
| H05 | noyau/config/firmware/NTSYNC | IOCTL et tests effectivement exécutés; fallback si non disponible |
| H06 | Win32 PE32/PE64 et WoW64 | même PE Windows de référence; tests ABI, pas seulement lancement |
| H07 | Intel/AMD iGPU et NVIDIA/AMD dGPU | pilotes natifs, Vulkan features/limits, R0.6 G01–G20 ciblés |
| H08 | Wi-Fi/Ethernet/Bluetooth/USB | connectivité et reconnect, périphériques domestiques |
| H09 | audio entrée/sortie, webcam, impression | usage autorisé et file d'attente correcte |
| H10 | veille/réveil batterie, hotplug, double GPU | aucune corruption, reprise et routage |
| H11 | DPI, AZERTY/FR/EN, multi-écran, accessibilité | navigation sans erreur, mesure avec Wayland/XWayland |
| H12 | isolation fichiers, prefix, sockets et réseau | refus des accès hors permission; groupes séparés |
| H13 | privilégèges et security policy | aucun gain de droits réels depuis exécutable Windows |
| H14 | profils GPU/portails et applications | permissions fonctionnelles et refus effectifs |
| H15 | chaîne upstream/CVE et version du runtime | identification et suivi support, sources et politique patches |
| H16 | Windows physique référent, application PE et comparaison A/B | suite reproductible au même matériel/version et trous documentés |
| U01 | metadata non authentique/corrompue/expirée | rien activé; trace expurgée |
| U02 | rejeu d'ancien manifest et gel de channel | fail-closed, dernier déploiement autorisé conservé |
| U03 | téléchargement interrompu/disk-full | système actif non remplacé |
| U04 | coupure à chaque phase de staging/commit et reboot | aucun boot impossible non récupérable; preuves de persistance |
| U05 | boot candidat sain / échec répété | bless lié au boot; essais bornés, retour connu |
| U06 | migration préfixe/DB et document pendant trial | cohérence et données conservées, migration incompatible bloquée |
| U07 | rollback de l'OS, du runtime et du profil séparément | ne mélange pas fichiers/versions; aucun downgrade réseau |
| U08 | révocation, rotation clé, recovery | rollback révoqué interdit, voie authentifiée; actif sain maintenu |
| U09 | deux demandes d'update simultanées | un seul transactionnaire, réconciliation durable |
| U10 | pilotes, GPU et firmware après update | version cohérente, pas de contournement signature |
| U11 | réseau lent/hors ligne, fuseau et horloge fausse | comportement défini, mise à jour différée sans perte de données |
| U12 | restauration depuis sauvegarde précédente | documents intacts, intégrité et accès vérifiés |

Mesures comparatives : espace libre avant/après, taille initiale et différentielle, durée staging/reboot, boot froid p50/p95 (séries et machine spécifiées), échec/reprise, CPU/RAM/SSD, consommation suspend, réussite de R1-Win et R1-G, nombre de régressions et temps moyen de maintenance. Ne pas publier de score global entre distributions sans essais identiques, population et pondération explicites.

## 10. Sources documentaires

Sources consultées le 28 décembre 2026; la plupart des pages web peuvent évoluer. Rapports et notes de versions ne sont pas une preuve des fonctionnalités actives de nos candidats.

- openKylin : [3.0 SP1, 12/11/2026](https://www.openkylin.top/news/4225-en.html), [3.0](https://www.openkylin.top/news/4099-en.html), [2.0 SP2](https://www.openkylin.top/news/3848-en.html), [architecture immuable OSTree](https://www.openkylin.top/news/3543-en.html), [KARE](https://www.openkylin.top/news/3491-cn.html), [KWRE/KARE/KMRE](https://www.openkylin.top/news/3726-cn.html), [compat-winapp](https://gitee.com/openkylin/compat-winapp/releases), [support et code Gitee](https://gitee.com/openkylin), [build 3.0](https://build.openkylin.top/openkylin/huanghe), [bulletin sécurité](https://www.openkylin.top/patch/), [ISO 3.0](https://releases.openkylin.top/3.0/).
- [Fedora Kinoite](https://fedoraproject.org/atomic-desktops/kinoite/), [Fedora Atomic 45](https://fedoramagazine.org/whats-new-for-fedora-atomic-desktops-in-fedora-linux-45/), [rebase et rollback 45](https://fedoramagazine.org/how-to-rebase-to-fedora-linux-45-on-silverblue/).
- [Ubuntu versions et échéances](https://ubuntu.com/project/docs/release-team/list-of-releases/), [HWE](https://ubuntu.com/kernel/docs/reference/hwe-kernels/), [chaîne de démarrage/TPM](https://ubuntu.com/os/docs/latest/reference/security-architecture/kernel-hardware-boundary/).
- [Debian 13 cycle et architectures](https://www.debian.org/releases/trixie/), [annonce Debian 13](https://www.debian.org/News/2025/20250809), [Aeon](https://aeondesktop.github.io/), [NixOS générations](https://wiki.nixos.org/wiki/NixOS/en).
- [Linux cycles](https://www.kernel.org/releases.html), [NTSYNC](https://docs.kernel.org/userspace-api/ntsync.html), [Landlock](https://docs.kernel.org/userspace-api/landlock.html), [seccomp](https://docs.kernel.org/userspace-api/seccomp_filter.html), [signature modules](https://docs.kernel.org/admin-guide/module-signing.html), [dm-verity](https://docs.kernel.org/admin-guide/device-mapper/verity.html), [fs-verity](https://docs.kernel.org/filesystems/fsverity.html).
- [systemd rootfs/UKI](https://systemd.io/ROOTFS_DISCOVERY/), [boot assessment](https://systemd.io/AUTOMATIC_BOOT_ASSESSMENT/), [OSTree](https://github.com/ostreedev/ostree), [bootc filesystem](https://bootc.dev/bootc/filesystem.html), [bootc sécurité](https://bootc.dev/bootc/security.html), [bootc rollback](https://bootc.dev/bootc/man/bootc-rollback.8.html).
- [TUF rôles et metadata](https://theupdateframework.io/docs/metadata/), [TUF security](https://theupdateframework.io/docs/security/), [specification](https://github.com/theupdateframework/specification), [fwupd](https://github.com/fwupd/fwupd).
- [Wine 11.0 notes, new WoW64](https://list.winehq.org/hyperkitty/list/wine-releases%40list.winehq.org/message/UL6L2GJ55VYUJ5KUMBZ3TZSXRFJ52QG6/), [Bubblewrap](https://github.com/containers/bubblewrap), [XDG Desktop Portal](https://github.com/flatpak/xdg-desktop-portal).

## 11. Prochaine étape

R0.8 : audit comparatif approfondi de Wine-Staging, Proton, Bottles/umu, CrossOver (documentation et composants autorisés), KWRE/compat-winapp, Winux, Lutris, Flatpak/OCI, autres moteurs complémentaires, rétroportages et politique de contributions amont. Distinguer briques réutilisables, simples orchestrateurs, technologies exclues par la contrainte sans VM et licences. R0.9 : consolider les modules et la qualification R1, ouvrir des ADR et préparer le banc physique. Aucune base de production n'est définitivement arrêtée.
