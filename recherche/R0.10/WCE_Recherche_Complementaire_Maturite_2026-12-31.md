# ArchiOS / WCE — Recherche avancée complémentaire et programme de qualification

**Date :** 31 décembre 2026. **Statut :** recherche documentaire et spécification des essais, **non** qualification expérimentale supplémentaire. 
**Cible :** première WCE Developer Preview x86-64 sur ArchiOS (Fedora Atomic/Kinoite de laboratoire, KDE Plasma/KWin/Wayland), moteur Wine 11 stable et Wine 12 RC en banc séparé.

## Résumé et distinction des preuves

Le corpus R0.3 (NT), R0.5 (écosystème applicatif), R0.6 (GPU et multimédia), R0.7 (distribution et sécurité), R1-S (84 assertions Win32, 252 comparaisons ciblées en VM) et R2.3 (7-Zip/OLE/XDND) est **suffisant pour développer** un contrôleur et un premier système. Il n'est pas suffisant pour revendiquer une maturité de production ou une compatibilité Windows générale.

Nouveau constat issu des sources amont datées : Wine **11.0 stable** documente NTSYNC et le nouveau WoW64 pleinement pris en charge ; Wine **12.0-rc3** est publié le **18 décembre 2026**. **Il faut comparer les comportements réels**, sans confondre capacités amont et activation sur la configuration ArchiOS. Microsoft confirme des modèles de déploiement différents pour les applications EXE/MSI non empaquetées, les packages MSIX et les dépendances Windows App SDK. DXVK/VKD3D-Proton ont des exigences GPU et des régressions possibles : épingler chaque combinaison.

**Garde-fou :** les logiciels Windows exécutés par Wine ne sont pas isolés automatiquement ; Wineprefix n'est pas un sandbox. Un dossier Flatpak ne confère pas à lui seul les propriétés de sécurité d'une application Windows installée hors Flatpak.

## P0 — Contrat de runtime, WoW64, NTSYNC et installations

### Décisions
1. **Wine 11.0 stable** = baseline x86-64 du MVP ; Wine 12.0-rc3 = candidat de comparaison, sans adoption automatique. Compiler et conserver les sources exactes, options de build, patchset, signature des dépendances, SHA-256, provenance.
2. Créer et tester des préfixes **64 bits**, et valider PE32 via **nouveau WoW64**. Ne pas considérer des préfixes `WINEARCH=win32` comme voie future principale : le modèle nouveau WoW64 les déprécie.
3. Activer NTSYNC uniquement si `CONFIG_NTSYNC`, périphérique, permissions et **trace d'usage réel** sont présents. Comparer mêmes PE/charges sous NTSYNC et chemin de repli WineServer, corréler correction fonctionnelle et performances.
4. Moteur WCE Controller en Rust : manifeste par digest/version, résolveur de capacités, lancement avec environnement contrôlé, stockage séparé des préfixes et documents, journaux filtrant les secrets.

### Expériences W1 (obligatoires)
- W1.01 : PE64 + PE32 identiques (création processus, registres, fichiers, Unicode, événements, handles), 3 répétitions ; même exécutable sur Windows de référence et Wine 11 puis 12 RC.
- W1.02 : R1-S S01-S12, avec et sans NTSYNC réellement tracé ; aucun TIMEOUT ou MISSING compté comme réussite.
- W1.03 : changement version Wine avec préfixe cloné, lancement et rollback ; migrations explicites, pas de downgrade supposé sans risque.
- W1.04 : crash du lanceur, crash WineServer, espace disque saturé, annulation d'installation ; aucune perte silencieuse de documents.
**Sortie P0 :** `wce doctor`, `wce init`, `wce run`, sélection runtime, manifestes et preuves reproductibles.

Sources : [Wine 11.0](https://list.winehq.org/hyperkitty/list/wine-releases%40list.winehq.org/message/UL6L2GJ55VYUJ5KUMBZ3TZSXRFJ52QG6/), [Wine 12.0-rc3](https://www.winehq.org/news/2026121801), [NTSYNC](https://docs.kernel.org/userspace-api/ntsync.html).

## P0 — Installation, identité applicative et transactions

Les déploiements **MSI** disposent d'une sémantique de rollback propre à Windows Installer ; **EXE** (Inno, NSIS, WiX Burn, InstallShield, ClickOnce) ne partagent pas un contrat unique. Les packages **MSIX** et Windows App SDK portent identités, frameworks et dépendances qui demandent d'autres vérifications. Ne pas déduire la compatibilité d'un seul installeur.

- W2.01 : installer, réparer, désinstaller 1 logiciel MSI et 1 logiciel EXE, en préfixes séparés ; comparer chemins, registre, raccourcis, services et code retour.
- W2.02 : installation interrompue (SIGKILL, machine reboot laboratoire, disque plein), puis récupération ; distinguer rollback MSI, snapshot cohérent du préfixe WCE et fichiers utilisateur hors préfixe.
- W2.03 : application WinForms/.NET Framework, puis WPF/.NET moderne, avec runtime explicitement choisi et légalement redistribuable ; tester clavier, fenêtres modales, impression, DPI, données.
- W2.04 : WebView2 : détecter le runtime attendu, tester l'initialisation `CoreWebView2`, rendu et messages web↔hôte ; si impossible, **marquer unsupported** plutôt que simuler la disponibilité.
- W2.05 : MSIX / Windows App SDK unpackaged / self-contained, chacun avec sa recette ; détecter architecture, registre de packages, dynamic dependencies et APIs manquantes sans promettre WinUI 3.
- W2.06 : prérequis VC++ Redistributable / .NET, vérification licences et empreintes ; jamais de téléchargement automatique opaque de DLL.
- Format de fiche : `app_id`, `version`, `installer_sha256`, `runtime_id`, `prefix_id`, `dependencies`, `validated_scenarios`, `limitations`, `rollback`.
**Sortie P0 :** `wce install`, `wce list`, `wce remove` et état installé cohérent. `remove` n'efface pas implicitement les documents utilisateur.

Sources : [MSI rollback](https://learn.microsoft.com/en-us/windows/desktop/msi/rollback-installation), [Windows App SDK deployment overview](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/deploy-overview), [WebView2](https://learn.microsoft.com/en-us/microsoft-edge/webview2/index).

## P0 — Isolement et chaîne d'approvisionnement

Menaces à expliciter : application Windows malveillante ou compromise, installateur arbitraire, runtime Wine/DLL contaminé, données du répertoire utilisateur, sockets Wayland/X11/D-Bus, GPU/audio, élévation de privilège, crash partiel, symlink/TOCTOU et update mal signé.

- W3.01 : lancer profil restreint sans accès global à `$HOME` ; fournir les seuls documents autorisés via sélection de fichiers et portail/broker, auditer ce que voit réellement le processus Wine.
- W3.02 : contrôler `no_new_privs`, namespaces, seccomp, Landlock/SELinux en **défense en profondeur**, limiter sockets et réseau selon profil ; ne pas affirmer qu'un seul outil ferme toutes les frontières.
- W3.03 : XWayland et presse-papiers : distinguer les applications qui partagent un display X11 ; tester la confidentialité inter-applications, exposition des chemins, drag/drop et clipboard.
- W3.04 : sandbox compatible avec impression, audio, capture, pilotes, installateurs ; chaque dérogation au sandbox doit être visible et contrôlée.
- W3.05 : manifeste SBOM, licences, origine des binaires, SHA-256, signatures quand disponibles, canal de mise à jour et retour arrière. Pas de DLL propriétaires ou codecs sans droits.
- W3.06 : récupérer données temporaires avec identifiant d'offre, preuve de fin de lecture, propriétaire d'origine, anti-symlink/anti-hardlink et preuve d'inactivité ; `XdndFinished` n'établit pas toujours la fin de lecture.

Sources : [Flatpak permissions](https://docs.flatpak.org/en/latest/sandbox-permissions.html), [Flatpak portals](https://docs.flatpak.org/en/latest/basic-concepts.html), [Landlock](https://docs.kernel.org/userspace-api/landlock.html).

## P1 — WCE Desktop Bridge / affichage

- Garder **Plasma 6 / KWin Wayland** ; exécuter Wine Wayland natif si le contrat applicatif est validé, et Wine X11/XWayland en **repli par application**. Ne pas forcer un backend unique pour tout le bureau.
- W4.01 : matrices Mutter/KWin/wlroots avec 7-Zip + Dolphin + PCManFM/Xfe ; URI physique/virtuel, choix de fenêtre, annulation, perte de sélection, fermeture de fenêtre, copie multiple, Unicode, chemins longs.
- W4.02 : comparer vrai pointeur/souris et événement synthétique, écran multi-DPI, coordonnées négatives, clavier AZERTY/IME, tactile, clipboard images/texte et fichiers.
- W4.03 : exposer un **fallback explicite de copie/extraction** pour tous les cas XDND non qualifiés, sans altérer le contenu.
- W4.04 : au moins deux processus Wine distincts, deux cibles ; traces réellement observées de `XdndSelection`, `SelectionRequest`, `SelectionNotify` et `XdndFinished`.
- W4.05 : intégration des raccourcis, fichiers associés, icônes, notifications, protocole D-Bus, lancement unifié avec menus Plasma.
**Règle de clôture R2.3-K :** borner le chantier ; les fonctionnalités inconnues restent expérimentales sans bloquer S1.

Sources : [XDND](https://www.freedesktop.org/wiki/Specifications/XDND/), [Wayland data device](https://wayland.freedesktop.org/docs/html/apa.html#protocol-spec-wl_data_device).

## P1 — GPU, DXVK, VKD3D, multimédia

Les versions DXVK 3.x et VKD3D-Proton 3.x changent les attentes Vulkan/pilotes et peuvent introduire des régressions. Ne jamais présumer qu'une version plus récente est meilleure pour tous les GPU. WineD3D doit rester une solution de repli lorsque mesurée. Séparer `vkd3d` embarqué Wine et **vkd3d-proton**, qui n'ont pas la même chaîne de versions.

- W5.01 : test d'inventaire GPU réel (PCI, DRM render nodes, Vulkan features/extensions et limites) ; Intel/AMD/NVIDIA et logiciel Vulkan de VM explicitement différenciés.
- W5.02 : D3D9, D3D11, D3D12, Direct2D, GDI, OpenGL, rendu de polices et images de référence ; comparaisons fonctionnelles (captures, pixel/hash tolérance documentée), pas seulement FPS.
- W5.03 : crash/hang GPU, `VK_ERROR_DEVICE_LOST`, VRAM saturée, cache shaders, écran externe/HiDPI, HDR si pris en charge.
- W5.04 : audio Windows (WASAPI/XAudio2) via Wine/FAudio/PipeWire : latence, échantillonnage, changement de périphérique, mic, enregistrement, permissions.
- W5.05 : Media Foundation/DirectShow : décodage, seek, conversion, synchronisation audio-vidéo et finalisation des fichiers ; codecs/licences explicités.
- W5.06 : comparer runtime graphique `DXVK` / `WineD3D` et `VKD3D-Proton` par profil sans substitution opaque.

Sources : [DXVK releases](https://github.com/doitsujin/dxvk/releases), [VKD3D-Proton changelog](https://github.com/HansKristian-Work/vkd3d-proton/blob/master/CHANGELOG.md), [Proton](https://github.com/ValveSoftware/Proton).

## P1 — Banc industriel, reproductibilité et observabilité

**Corpus initial proposé :** 20 applications légalement accessibles, réparties en : 2 gestionnaires d'archives, 3 utilitaires Win32 classiques, 2 installateurs MSI, 2 EXE modernes, 2 WinForms, 2 WPF, 1 WebView2, 2 traitements de fichiers, 2 outils graphiques D3D, 2 applications réseau/communication. Ne pas en faire un « taux global de compatibilité Windows » : la couverture est échantillonnée.

**Par application/version :** installation / lancement / 3 opérations métier / sauvegarde / fermeture / reprise / réparation / désinstallation ; capture référence Windows + Wine, logs filtrés et SHA-256. Versions exactes et environnement (CPU, GPU, drivers, Wine, kernel, Wayland/X11, compositor, flags).

- B1 : smoke par commit des contrôleurs, parseurs, contrôles d'intégrité.
- B2 : campagnes nightly Wine x64/PE32 et comparaison Windows / Wine en VM.
- B3 : campagnes hebdomadaires GPU et desktop (KWin, Mutter, wlroots, matériel).
- B4 : régressions prolongées et injection de panne ; identifier flakiness et conditions d'intermittence.
- B5 : mise à jour système et runtime, rollback et sauvegarde/restauration des préfixes/données.
- B6 : catalogue de profils et contraintes ; un statut « certifié ArchiOS » doit citer son périmètre exact.
- B7 : critères de patch : reproduction, tests de comportement, propriété, compatibilité Wine amont, maintenance, date de réévaluation, provenance licence.
- B8 : métriques : taux de succès *par corpus figé*, temps de démarrage p50/p95, CPU/RAM/GPU, crash/heure, temps de récupération, nombres de régressions critiques. Éviter tout score sans dénominateur.

**Attention contribution amont :** Proton indique explicitement dans son README de ne pas utiliser des LLM pour générer/contribuer du code au dépôt ou sous-module Wine. Consulter les politiques des projets ciblés avant toute proposition, maintenir les expérimentations ArchiOS séparées.

Sources : [Proton README](https://github.com/ValveSoftware/Proton), [Wine upstream](https://gitlab.winehq.org/wine/wine).

## P2 — ARM64 et compatibilité matériel

La première cible est **x86-64**. FEX est un émulateur x86/x86-64 en espace utilisateur sur Linux ARM64 ; Hangover combine Wine et traduction/transition entre architectures. Ce sont des candidats de recherche après une preview x86-64 stable ; leur existence ne confère aucune certification aux applications Windows x64 sur ARM64.

Sources : [FEX](https://github.com/FEX-Emu/FEX), [Hangover](https://github.com/AndreRH/hangover).

## Matrice de décisions et premiers livrables

| Ordre | Livrable | Critère de sortie |
|---|---|---|
| 1 | `WCE Controller M0` + manifestes de runtime + `wce doctor/init/run` | builds déterministes, erreurs lisibles, PE64 et PE32 testés |
| 2 | Gestion de préfixes et installateurs `wce install/list/remove` | EXE/MSI avec données persistantes, annulation, rollback testé |
| 3 | S1 ArchiOS bootable en VM + bureau Plasma | boot, réseau, audio, une application Linux et une Windows |
| 4 | Sandbox et permission broker | aucune fuite vers documents interdits dans le profil restreint |
| 5 | Base de compatibilité 20 applications | fiches PASS/FAIL, Windows/Wine, versions et captures |
| 6 | R2.3-K clôture bornée + intégration desktop | zéro substitution dans scénarios qualifiés, fallback explicite |
| 7 | GPU et médias réels | Intel/AMD/NVIDIA selon matériel, données de référence, pas d'extrapolation VM |
| 8 | Developer Preview x86-64 | rollback testé, deux applications Windows lancées depuis Plasma, données préservées |

## Registre d'incertitude : ce qu'on ne sait toujours pas

1. Comportement réel de plusieurs Wine 11/12 avec NTSYNC activé dans le noyau Fedora choisi.
2. Robustesse d'installateurs MSI/EXE et de dépendances réelles à travers crash/rollback.
3. Compatibilité réelle des applications WebView2, WinUI 3, MSIX ; aucune promesse d'équivalence Windows App SDK.
4. Sémantique des transferts XDND entre KWin/Wine native Wayland et applications variées, avec concurrence réelle.
5. Sécurité du confinement sans casser les services COM/IPC, pilotes et intégrations desktop.
6. Performances/robustesse GPU hors VM et coût des overlays/runtimes graphiques.
7. Coût opérationnel d'entretien des correctifs au fil des versions Wine et de Fedora.
8. Gouvernance des patches et licences tierces, sécurité d'approvisionnement, confidentialité des logs.
9. Portabilité ARM64/WoW64 réelle (reportée).

## Conclusion opérationnelle

**Clôturer les études générales** R0 comme base suffisante ; ne rouvrir une recherche ciblée que si un essai démontre une divergence ou une API manquante. Construire **maintenant** WCE Controller et l'image Fedora/Plasma en parallèle. La maturité se prouve par une matrice stable d'applications, de données, de pannes et de matériels, pas par le nombre de patchs ni de tests synthétiques.

Ce rapport n'ajoute **aucun** PASS Wine/Windows, aucun fichier ISO et ne promeut aucun patch expérimental sur `main`.
