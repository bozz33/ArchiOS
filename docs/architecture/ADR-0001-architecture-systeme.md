# ADR-0001 — Architecture matérielle et logicielle d'ArchiOS

- Date : 2026-12-31
- Statut : **retenue pour le prototype S0/S1** ; la sélection de distribution de production reste soumise aux recettes.
- Portée : architecture de la première image ArchiOS, choix du bureau et intégration progressive de WCE.
- Origine : études R0.6/R0.7, plan de convergence du 31 décembre, décision de pilotage.

## 1. Architecture processeur

**Cible prioritaire : x86-64 (AMD64)**, processeurs Intel et AMD 64 bits, système et utilisateurs 64 bits, démarrage UEFI. C'est la plateforme de référence pour les premiers binaires, l'ISO, WCE et les essais physiques.

**Cible future : ARM64 (AArch64)**, comme portage indépendant après une version développeur x86-64 stable. Fedora Kinoite fournit des images aarch64, mais cela **ne prouve pas** l'exécution des PE Windows x86/x64 sur ARM64. Évaluer séparément FEX et Hangover, l'émulation d'instructions et le coût graphique/CPU. ARM64 n'est pas un prérequis du MVP.

**Compatibilité applicative sur x86-64** : PE Windows x64 via Wine/WCE ; PE32 via WoW64 si effectivement qualifié. NTSYNC uniquement si noyau, configuration, droits et tests réels le permettent. Ne pas promettre une compatibilité Windows générale.

## 2. Socle OS et bureau

| Couche | Choix S0/S1 | Contraintes |
|---|---|---|
| Base de laboratoire | Fedora Kinoite 45 / Fedora Atomic Desktop | Référence provisoire ; qualifier image, chaîne d'approvisionnement, pilotes et installation |
| Noyau et pilotes | Linux natif maintenu et signé par la distribution | Pas de fork noyau initial ; conserver correctifs de sécurité |
| Déploiement système | OSTree / rpm-ostree initialement | Tester rollback, versions et cohérence /etc /var /home ; ne pas multiplier les backends |
| Session graphique | KDE Plasma 6, KWin / Wayland | XWayland pour applications non natives ; session X11 laboratoire si nécessaire |
| Interface ArchiOS | Thème et composants Plasma, Qt 6 / QML | Ne pas réécrire KWin ou Plasma sans limitation prouvée |
| Fichiers | Dolphin au départ | Intégration WCE et XDND prouvée par tests, aucune promesse universelle |
| Apps Linux | Flatpak en priorité, RPM pour socle/intégration | Respecter permissions et portails |
| Audio et portails | PipeWire/WirePlumber, xdg-desktop-portal | Droits explicites pour microphone, écran et documents |

openKylin 3.0 SP1 / KWRE reste **candidat comparatif** ; Ubuntu LTS / Debian sont des témoins de maintenance et de matériel. Aucun résultat de benchmark A/B physique n'a encore ratifié le choix final.

## 3. WCE — moteur de compatibilité Windows

- Adapter et versionner Wine, winewayland/winex11, WoW64, DXVK, VKD3D-Proton, FAudio et composants autorisés, sans les réimplémenter par défaut.
- WCE Controller : **Rust**, orchestration/profils d'applications, versions runtime, droits, diagnostics, installation, santé et rollback ; interfaces interprocessus D-Bus avec privilèges minimaux.
- Éléments C/C++ upstream conservés dans le runtime de compatibilité ; Rust n'est pas une substitution à chaque bibliothèque existante.
- Runtime Wine et graphiques versionné indépendamment de l'OS et des données ; préfixes isolés par application/profil et documents persistants.
- Branches : `recherche` pour patchs Wine non qualifiés ; `main` pour outils et composants admis avec tests. Les correctifs XDND R2.3 ne sont **pas** encore une image système intégrée.

## 4. Identité visuelle ArchiOS Desktop

**Objectif UX** : habitudes familières de Windows 11 (barre des tâches, menu, fenêtres, recherche), mais identité originale ArchiOS, sans copie des ressources de Microsoft. Ne pas présumer de détails non publiés de Windows 12.

Concept initial :
- barre des tâches inférieure, centrée et repositionnable ;
- menu ArchiOS réunissant logiciels Linux et Windows avec indications de compatibilité ;
- explorateur Dolphin intégré aux actions WCE, sans créer un fork avant besoin démontré ;
- centre de contrôle, recherche, centre d'applications et console WCE ;
- thèmes *Signature*, *Obsidian*, *Aurora*, avec modes clair/sombre, accessibilité, clavier AZERTY et écrans HiDPI ;
- identités propres (logo, fonds, icônes et sons), sous licences appropriées.

**Maquettes requises avant personnalisation approfondie** : (1) bureau/barre, (2) menu/recherche, (3) explorateur, (4) paramètres, (5) centre d'applications, (6) gestionnaire WCE. Livrer variantes 1920×1080, 1366×768, HiDPI, clavier et fenêtres modales. Une maquette n'est pas un bureau fonctionnel.

## 5. Architecture logique

```text
ArchiOS Desktop (Plasma 6 / KWin Wayland / Qt-QML)
   | Linux desktop apps / Flatpak         | Windows apps (PE32/PE64)
   | portals, PipeWire, Dolphin           | Wine/WCE + DXVK/VKD3D
   +----------------------+---------------+
                          |
                WCE Controller (Rust)
              profils, privilèges, versions
                          |
      Fedora Kinoite Atomic (rpm-ostree) — OS image
                          |
          Linux kernel + DRM/KMS + native drivers
```

Le contrôleur n'intercepte **pas** obligatoirement les appels Win32 ou Vulkan ; la vue est logique, pas un graphe des appels systèmes.

**Trois cycles de vie distincts** : (A) déploiement système signé/rollback, (B) runtime WCE qualifié par version et digest, (C) applications, préfixes, état et documents indépendants. Aucun rollback système ne doit supprimer les fichiers utilisateur.

## 6. Critères avant annonce d'une version développeur

- S0 : geler versions, provenance, sommes et licences ; matrice de décision Fedora/openKylin/Ubuntu ; choix réversible.
- S1 : construire une image x86-64 UEFI démarrable et installer en VM, puis confirmer démarrage, bureau, réseau, son, mises à jour et rollback. **Aucune ISO ArchiOS n'existe encore.**
- S2 : WCE installe et lance plusieurs applications Windows réelles, mesure intégrité, fonctions, crash, isolation et désinstallation.
- S3 : GPU/DirectX, impression, périphériques, sécurité et performance ; test matériel physique distinct, sans extrapolation VM.
- S4 : installation x86-64 sur matériel Linux dédié, qualification UEFI/Secure Boot, pilotes et récupération ; ARM64 seulement plus tard.

## 7. Sources et décisions connexes

- [Recherche R0.7 (base Linux, sécurité et mises à jour)](https://github.com/bozz33/ArchiOS/blob/recherche/recherche/R0.7/WCE_Recherche_R0.7_Socle_Linux_Securite_Mises_a_jour_2026-12-28.md)
- [Recherche R0.6 (graphismes, Wayland et GPU)](https://github.com/bozz33/ArchiOS/blob/recherche/recherche/R0.6/WCE_Recherche_R0.6_Graphismes_GPU_Multimedia_2026-12-28.md)
- [Plan de convergence](https://github.com/bozz33/ArchiOS/blob/recherche/recherche/PLAN_CONVERGENCE_ARCHIOS_2026-12-31.md)
- [Fedora Kinoite — téléchargements et architectures](https://fedoraproject.org/atomic-desktops/kinoite/download/)
- [FEX-Emu](https://github.com/FEX-Emu/FEX) et [Hangover](https://github.com/AndreRH/hangover) — candidats ARM64 non qualifiés.

**Décision pratique : lancer S0/S1 sur x86-64 + Fedora Kinoite/KDE ; concevoir le bureau ArchiOS avant personnalisation profonde ; conserver ARM64 dans la feuille de route, sans l'annoncer comme supporté.**
