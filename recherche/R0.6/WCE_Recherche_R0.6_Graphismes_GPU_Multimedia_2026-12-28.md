# ArchiOS — WCE R0.6 : graphismes, GPU et multimédia
**Date : 28 décembre 2026 (Abidjan)**  
**Statut :** recherche documentaire, lecture de code et sondes natives limitées terminées. Qualification fonctionnelle Windows/Wine et matérielle non réalisée.

## 1. Conclusions exécutives

ArchiOS vise un système Linux x86-64 capable d'exécuter des applications Windows sans Windows invité et sans machine virtuelle requise chez l'utilisateur. Le noyau, les pilotes et le bureau restent Linux. WCE (Windows Compatibility Engine) est le nom de travail du moteur, non celui du système.

Le GPU est une chaîne : application Win32 → API DirectX/OpenGL/Vulkan/compute → implémentation utilisateur Wine ou traduction → pilote natif Linux → noyau/firmware/GPU → surface de présentation/compositeur. Une application peut posséder un rendu 3D correct tout en échouant en vidéo, HDR, interop CUDA, capture, impression, gestion colorimétrique ou audio professionnel.

Résultats :
- 88 lectures de fichiers récupérées sur 101 tentatives (dont 48 Wine, deux tags ; 20 DXVK, deux tags ; 8 VKD3D-Proton ; 12 autres sources). Certains fichiers comparés sur deux tags sont comptés deux fois. Le journal initial détaillé n’a pas été conservé ; l’inventaire reconstitué des chemins cités et les SHA vérifiés figurent en annexe.
- DXVK v2.7 et v3.1 exigent tous deux maintenance5 ; v3.1 élargit sensiblement ses prérequis : 39 contre 51 appels de macros de fonctionnalités explicitement marquées requises dans le bloc inspecté. Ce n'est pas un score de compatibilité.
- VKD3D-Proton v3.2 requiert un ensemble de capacités Vulkan bien plus précis que le seul numéro 1.3 ; il s'appuie sur DXGI de DXVK. Le choix du couple DXVK/VKD3D-Proton doit être validé atomiquement.
- Dans Wine 11.0 et 11.18, plusieurs opérations DXVA2, les fonctions de couleur/HDR de la swapchain D3D11 Wine intégrée et la finalisation IMFSinkWriter sont des lacunes statiquement confirmées. DXVK contient déjà un chemin DXGI de gestion de couleur et HDR, mais ni son comportement ni la chaîne d'affichage HDR ne sont qualifiés.
- Test natif : Vulkan loader 1.4.309 chargé, vkCreateInstance retourne -9, aucun périphérique DRM ni manifeste ICD Vulkan dans les emplacements usuels inspectés ; OpenCL loader présent, clGetPlatformIDs retourne -1001 et aucun platform ID. Deux voies bloquées. Rendu EGL/GLES logiciel réellement exécuté avec llvmpipe : pixels exacts. FFV1 RGB et FLAC PCM : deux allers-retours sans perte réussis. Trois validations natives et deux diagnostics bloqués, pas « 5/5 ».
- Aucun programme Windows, aucune accélération GPU physique, aucune version de DXVK/VKD3D compilée ou lancée. Pas de FPS mesuré, ni de certification Adobe, Autodesk ou jeux vidéo.

**Décisions d'architecture proposées** : WCE Graphics & Media Engine en Rust pour le contrôle/profilage/installation, briques amont existantes pour la traduction. Pilotes Linux natifs, aucun pilote WDDM Windows injecté dans ring 0. WineD3D/OpenGL et éventuellement son chemin Vulkan comme alternatives qualifiées, pas un basculement silencieux. Wayland privilégié mais XWayland/X11 disponibles selon profil. Logiciel CPU uniquement en mode explicitement dégradé, si l'application est réellement qualifiée.

## 2. DirectX : le contrat n'est pas le nom de version

| Surface Windows | Chemin initial recommandé | Points à qualifier |
|---|---|---|
| DDraw/D3D1–7 | WineD3D + chemin legacy intégré | palettes, modes plein écran, textures, 16 bits, GDI |
| D3D8/9 | DXVK selon matériel ; WineD3D alternatif | D3D9Ex, caps, fixed function, fences, reset, fonctionnalités 9On12 |
| D3D10 | DXVK d3d10core + d3d11 + DXGI | feature levels, formats, état et rendu |
| D3D11 | DXVK d3d11 + DXGI ; WineD3D | 11.x, deferred contexts, compute, shared resources, interop |
| D3D12 | VKD3D-Proton + DXGI DXVK qualifié ensemble ; VKD3D Wine alternatif | queues, root signatures, PSO, memory heaps, DXIL, barriers, fences, ray tracing, feature tiers |
| OpenGL Windows / WGL | Wine opengl32 → pilote GL natif (ou Zink selon profil) | contextes, extensions ARB, WGL, swap, partage |
| Vulkan Windows | Wine Vulkan thunk + WSI → loader/ICD Linux | extensions réellement exposées, handles, allocations, external memory, surfaces |
| D2D/DirectWrite/WIC/GDI | implémentation Wine, polices et intégration native | fidélité UI, glyphes, lecture d'images, DPI, impression, ICC |
| Compute Windows | passerelles OpenCL/CUDA/NVAPI selon fournisseurs et profils | tables ABI, fonctions, pilotes, mémoire, kernels, interop DX |

DirectX 12 est un ensemble de contrats, non une capacité binaire unique. Les feature levels, shader models, format support, resource binding, mesh/raytracing tiers et fonctions vidéo doivent être inventoriés séparément. Le résultat d'une création de device est insuffisant à lui seul pour garantir chacun des scénarios. Ne pas annoncer de faux feature level.

### 2.1 WineD3D / Wine Vulkan

Dans Wine 11.0, wined3d/directx.c 3484–3490 sélectionne un adapter Vulkan pour le renderer correspondant, sinon un adapter GL (ou mode no3d). wined3d/wined3d_main.c 443–459 traite les choix de renderer. adapter_gl.c 1242 et suivantes cartographie les fonctionnalités GL vers les feature levels ; adapter_vk.c contient les chemins de capacités et de ressources Vulkan. wined3d/swapchain.c matérialise la présentation. Ce n'est donc pas rigoureux de décrire WineD3D comme exclusivement OpenGL.

Le chargeur Wine d3d12/d3d12_main.c 284–368 passe par vkd3d_create_device. winevulkan/vulkan.c et loader.c + win32u/vulkan.c exposent et adaptent les objets Vulkan vers le côté hôte, y compris les handles et surfaces. Une DLL Win32 ne peut pas charger/libérer arbitrairement un objet natif Linux. Les callbacks, chaînes pNext, structures 32/64 bits et extensions ont leurs propres exigences ABI.

La présence de fonctions d3d11, DXGI ou OpenGL Wine ne prouve pas tous leurs comportements. Préserver les tests amont, éviter les overrides partiels. Le SDK DirectXShaderCompiler (DXC) contient le compilateur HLSL/DXIL et des outils de validation ; compilateur n'est ni runtime D3D12 ni pilote.

### 2.2 DXVK v2.7 → v3.1 : seuils qui changent

Les README des tags documentent les DLL requises : d3d8 avec d3d9, D3D9 seule, D3D10 avec d3d10core/d3d11/dxgi, D3D11 avec d3d11/dxgi. Le bon emplacement des DLL dépend du mode WoW64/architecture du prefix ; les runtimes doivent être installés comme ensemble cohérent et restaurables avec les overrides.

Dans v3.1, src/dxvk/dxvk_instance.h ligne 12 fixe VK_API_VERSION_1_3 ; src/dxvk/dxvk_device_info.cpp configure et vérifie des capacités requises. On compte les lignes qui commencent par ENABLE_FEATURE ou ENABLE_EXT_FEATURE, avec exactement un troisième argument true ; elles sont des déclarations de fonctionnalités requises, pas des extensions totales, pas la totalité des règles ni la qualité d'un driver.

| Tag | Macro-feature marquée true | Écart |
|---|---:|---:|
| v2.7 | 39 | — |
| v3.1 | 51 | +12 |

Les ajouts exacts sont recensés dans le fichier delta généré (voir Annexe B). Maintenance5 est déjà requise dans v2.7 (ligne 873) et v3.1 (1035). Une version Vulkan seule n'établit pas ces features.

DXVK 3.0 a remplacé l'ancien traducteur shader par dxbc-spirv (notes de release). Ce dernier apparaît comme sous-projet dans meson.build v3.1 (177–178) et .gitmodules. Il faut préserver la cohérence de la chaîne de shaders DXBC ancien et nouveaux modèles supportés, ne pas supposer qu'un SPIR-V valide donne systématiquement le bon rendu ou le même ordre des opérations. Tests de shaders et comparaisons d'images avec tolérances déclarées avant qualification.

Cas limite confirmé : DXVK v3.1 d3d9/d3d9_main.cpp 106–117 avertit que 9On12 est non implémenté tout en redirigeant vers la création D3D9. Un résultat de création d'objet ne prouve donc pas l'interopération avec les ressources D3D12. Les projets Microsoft D3D11On12 et D3D12TranslationLayer sont de bonnes références conceptuelles ; D3D11On12 est une couche DDI et non l'API D3D11 complète. Ils ne constituent pas un pilote Linux prêt à installer.

### 2.3 VKD3D-Proton v3.2

Le README tagué, 17–35, indique Vulkan 1.3, des fonctionnalités de descriptor indexing, au moins un million de descriptors UpdateAfterBind pour les catégories mentionnées sauf uniform buffers, samplerMirrorClampToEdge et shaderDrawParameters, VK_EXT_robustness2 et VK_KHR_push_descriptor ; certaines extensions supplémentaires sont recommandées. Ce contrat documentaire ne remplace pas le contrôle de code et un essai réel.

libs/vkd3d/device.c, ligne 145 et 1811–1817 : extension descriptor heap conditionnelle et rattachement des fonctionnalités à la chaîne Vulkan. command.c/resource.c/state.c/swapchain.c : gestion du cycle de vie des commandes, ressources, états et présentation. Notes v3.2 : chemin descriptor heap activé par défaut ; ancien chemin descriptor buffer encore disponible dans certains cas. Qualifier chacun par GPU ; ne pas présumer qu'un GPU prend en charge les deux chemins.

README 179–180 : le projet dépend du DXGI partagé avec DXVK 2.1+. Dimensionner le couple versionné comme un tout : un même dxgi.dll, pas de mélange aléatoire entre Wine/DXVK/VKD3D-Proton dans un profil. Garder les versions antérieures techniquement qualifiées et compatibles avec les mises à jour de sécurité ; si elles deviennent trop obsolètes, déclarer le matériel non pris en charge au lieu de désactiver des protections.

## 3. Audit précis de trois lacunes multimédia et HDR

### 3.1 DXVA2 et vidéo Direct3D

Les tags Wine 11.0 et 11.18 ont un blob identique pour dlls/dxva2/main.c (c74c0116d227d806c7c732580a5394040f4aa8db). Pour la voie device_manager_decoder_service, les quatre méthodes suivantes renvoient E_NOTIMPL :

| Méthode | Lignes (les deux tags) |
|---|---|
| GetDecoderDeviceGuids | 688–694 |
| GetDecoderRenderTargets | 696–702 |
| GetDecoderConfigurations | 704–710 |
| CreateVideoDecoder | 712–720 |

Wine d3d11/device.c 7746–7760 (11.0) crée un objet decoder avec un avertissement de stub ; 7831–7847 fournit count/profile par WineD3D ; 7850–7868, CheckVideoDecoderFormat, GetVideoDecoderConfigCount et GetVideoDecoderConfig retournent E_NOTIMPL. Les fonctions correspondantes en 11.18 sont à 7866–7884 ; leurs corps doivent être vérifiés pour la qualification, et la lecture statique de l'autre tag confirme le même motif. Ne pas conclure de ces gaps que toutes les voies de décodage Wine sont impossibles.

**Conséquence :** un jeu ou un logiciel de montage peut rendre ses menus et sa 3D, mais ne pas négocier le vrai décodeur vidéo matériel. Les tests DXVA/D3D11 Video et Media Foundation sont des gates séparées.

### 3.2 Finalisation du fichier multimédia

Wine mfreadwrite/writer.c : sink_writer_Finalize retourne E_NOTIMPL dans 11.0 (770–775) et 11.18 (903–908), malgré les chemins BeginWriting, WriteSample, Flush. Il est dangereux de considérer un export réussi parce que des samples ont été écrits : le fichier doit être finalisé, rouvert et décodé, sa durée et ses timestamps vérifiés.

Le premier correctif ciblé éventuel doit découler d'une reproduction avec un petit PE de recette et comparaison Windows (source reader/sink writer, sans fichiers de clients), pas d'un remplacement de E_NOTIMPL par S_OK.

### 3.3 Couleurs et HDR : comparaison DXGI

Wine DXGI d3d11_swapchain_CheckColorSpaceSupport / SetColorSpace1 / SetHDRMetaData retournent E_NOTIMPL aux lignes 828–843 et 858–864 de 11.0, 883–898 et 913–919 de 11.18. DXVK v3.1 src/dxgi/dxgi_swapchain.cpp fournit des corps 639–700, et délègue des opérations au presenter (1015, 1034–1037). C'est un candidat plus substantiel pour ce sous-domaine, pas une preuve de HDR effectif sur écran.

Valider la chaîne entière : espace colorimétrique (sRGB/scRGB/PQ/HLG selon contrat), EOTF, format 10 bits ou float, transfert des métadonnées HDR10, ICC, tonemapping, compositeur, KMS, EDID, écran et mode SDR. Recettes couleur mesurées; ne jamais simuler faussement un écran HDR ou une carte certifiée.

## 4. Pilotes, matériel, OpenGL, OpenCL, CUDA et NVAPI

| Fabricant | Chemin Vulkan à qualifier | GL / compute / vidéo |
|---|---|---|
| AMD GCN/RDNA | Mesa RADV + amdgpu selon génération | radeonsi, OpenCL selon runtime/ROCm pris en charge, VA-API selon matériel |
| Intel | Mesa ANV + i915/xe selon GPU | Iris/crocus selon génération, runtime OpenCL/Level Zero qualifié, VA-API |
| NVIDIA | pilote natif NVIDIA officiel ou NVK/Nouveau (support par GPU et noyau) | GL natif ou Zink selon profil, CUDA et NVENC/NVDEC via pile NVIDIA qualifiée |
| GPU ancien / pas de GPU | WineD3D alternative, llvmpipe logiciel pour GL, lavapipe éventuel pour Vulkan si installé | dégradé explicite, aucune promesse de performances ou de feature levels modernes |

Mesa RADV cible AMD ; NVK est le pilote Vulkan libre NVIDIA et Mesa documente son couplage avec Zink pour OpenGL sur certaines générations. Zink projette OpenGL vers Vulkan : il dépend des capacités du pilote Vulkan, ne crée pas de capacité manquante. llvmpipe effectue le rendu CPU ; lavapipe correspond à un pilote Vulkan logiciel distinct. Aucun des deux ne remplace indistinctement un GPU pour les workloads modernes.

Le catalogue de qualification doit stocker PCI ID, vendor/device ID, version noyau, module, firmware, Mesa/pilote propriétaire, ID pilote et device UUID Vulkan, révision ICD, APIs/limits/features/extensions, VRAM/budget, format support, types de queues, extension mémoire/timeline, surface/session graphique, présélection iGPU/dGPU et versions Wine/DXVK/VKD3D. Ne pas stocker les identifiants machine privés dans les rapports publics ; hacher ou limiter les identifiants à la configuration de test.

OpenCL : code Wine 11.0 et 11.18 identique pour pe_thunks.c et unix_thunks.c. clGetPlatformIDs PE (426–431) appelle OPENCL_CALL ; wrap_clGetPlatformIDs côté Unix (386–391) appelle le runtime OpenCL natif. Un loader OpenCL installé n'est pas une implémentation de device : Khronos exige un ICD réel. Rusticl de Mesa est un candidat OpenCL basé sur Gallium ; sa documentation précise les restrictions d'activation par pilote. Qualifier compilation, kernel NDRange, images, buffers, synchronisation, FP64, erreurs et interop plutôt que promettre « OpenCL complet ».

CUDA : aucune passerelle nvcuda.c au chemin Wine amont tenté ; ce 404 isolé ne prouve pas une absence générale. SveSop/nvcuda est un pont basé sur Wine-Staging, son README décrit un build 64 bits distinct et des limitations d'interop DirectX. Candidat expérimental, pas composant de production acquis. NVIDIA documente la correspondance de versions driver/toolkit et conditions de compatibilité mineure ; un runtime CUDA Linux ne constitue pas une DLL Windows CUDA. Qualifier ABI, appels driver/runtime, kernels, contexte, mémoire, événements, PTX/cubin et interop graphics/compute par matériel. Ne pas exposer un périphérique illimité à tous les processus, ne pas déclarer un faux GPU NVIDIA.

DXVK-NVAPI est une implémentation alternative de certaines fonctions NVAPI sur DXVK/VKD3D-Proton. README documente DLSS, Reflex, PhysX et requêtes de topologie, mais ce n'est pas l'intégralité des APIs NVIDIA ni CUDA/NVENC. Ne pas mélanger ces familles. Toute DLL propriétaire requiert vérification de provenance et des droits de redistribution ; aucune falsification, attestation ou bypass.

## 5. Bureau, Wayland/X11 et 2D professionnels

Wine 11.0 winewayland.drv/vulkan.c 42–58 : crée une surface Wayland native à partir de la fenêtre hôte ; en 11.18 41–55 le paramètre évolue vers client_surface, et l'appel host reste. Wine winex11.drv/vulkan.c 50–63 crée une surface Xlib. Les deux voies sont réellement présentes dans les tags étudiés.

Ordre de qualification : Wayland natif, XWayland en repli d'application si les fonctions le nécessitent, session X11 de test si nécessaire. Ne pas obliger le bureau entier à basculer pour un seul programme. X11 a un modèle d'accès interclients différent ; limiter le partage du display/socket dans les profils isolés. Tester drag/drop, IME, clavier, clipboard, saisie relative, souris verrouillée, tablette, multi-écran, changement DPI, plein écran, hotplug, alt-tab, fenêtrage modal, composition transparente et accessibility APIs Windows.

DirectWrite dwrite/font.c, D2D d2d1/device.c et Windows Imaging Component windowscodecs/main.c sont des points amont, mscms/profile.c traite les profils. Pour CAO, bureautique et graphisme : vérifier rendu de glyphes et texte, polices autorisées, ICC, zoom, impression PDF, cache et exactitude des coordonnées, antialiasing, GDI et Direct2D interop. Un benchmark de FPS de jeu ne mesure pas ce contrat métier.

## 6. Chaîne vidéo et audio

### 6.1 Media Foundation / DirectShow

Microsoft Media Foundation comporte sources, transforms (MFTs), sinks, sessions et les modes Source Reader/Sink Writer. DirectShow historique utilise des graphes de filtres. Wine quartz/filtergraph.c, mfplat/main.c, mfreadwrite reader/writer, mfmediaengine/main.c et winegstreamer wg_transform/wg_parser montrent les voies de translation. Winegstreamer/unixlib.c 43–44 distingue callbacks des threads GStreamer et TEB Wine ; un callback inter-ABI doit conserver sémantique de thread et synchronisation.

Proposition :
- Réutiliser Wine Media Foundation/DirectShow et GStreamer en amont ; préférer des plugins autorisés, versionnés et autorisés par profil. FFmpeg est un outil complémentaire de test/diagnostic et, après examen, de traitement ; il ne remplace pas automatiquement les interfaces COM MFT et DirectShow ni leurs callbacks.
- Séparer démultiplexage, décodage, conversion de pixels, encodage, synchronisation A/V, capture et stockage. Accélération Linux VA-API, NVDEC/NVENC ou Vulkan Video lorsqu'exposés et qualifiés ; pas d'activation simplement parce qu'un codec est mentionné par une bibliothèque.
- Tester H.264, HEVC, AV1, VP9, AAC, Opus, FLAC selon composant et droits applicables ; profils, bit depth, chroma, résolution, timestamps, seek, frames reorder, VFR, reprise, B frames, finalisation et corruption. Ne pas redistribuer codecs/licences propriétaires ni DRM sans droits ; échec explicite pour flux protégés non supportés.
- Mesurer zéro-copy/mémoire partagée, surfaces D3D11/D3D12, DMA-BUF, fences et transferts CPU/GPU. Un décodage logiciel fonctionnel est une route différente d'un décodage matériel certifié.

### 6.2 Audio

Wine mmdevapi/client.c expose client audio ; winepulse.drv/pulse.c 1132 contient le chemin création de stream PulseAudio, winealsa.drv/alsa.c 612 appelle snd_pcm_open ; xaudio2_7/xaudio_dll.c utilise FAudio ; dsound/dsound.c fournit une partie DirectSound. Le projet FAudio documente son objectif de reproduire XAudio2, X3DAudio, XAPO et XACT3 avec tests différentiels. PipeWire implémente un serveur PulseAudio via pipewire-pulse, ce qui en fait le backend candidat sans réécrire toutes les interfaces audio Wine.

Chemin : WASAPI/MMDevice/DirectSound/XAudio2 → Wine/FAudio → client PulseAudio/ALSA → PipeWire (WirePlumber pour session/policy) → ALSA/pilote Linux. Le passage par ALSA direct constitue une route de test particulière, pas le défaut généralisé. WASAPI shared et exclusive ont des garanties différentes ; mesurer périodicité, buffers, clock, latence, glitches/xruns, capture, hotplug, multi-canal, format, routing, synchronisation et isolation. ASIO nécessite une qualification et des composants dédiés ; analyser WineASIO/JACK séparément, aucun support revendiqué. La capture micro et écran utilise une permission explicite et un broker/portail, pas l'accès libre au device hôte.

## 7. WCE Graphics & Media Engine (proposition)

```
WCE Preflight / Profile / Package Runtime (R0.5)
                 |
Hardware Capability Inventory -> versioned compatibility matrix
                 |
Graphics/Media Profile Resolver -> verified recipe, allow/deny, explicit degradation
                 |
  +--------------+---------------------------------------------+
  | D3D8–11 DXVK or WineD3D | D3D12 VKD3D* | OpenGL / Vulkan   |
  | Media Foundation / DirectShow | WASAPI/FAudio | OpenCL     |
  +--------------+---------------------------------------------+
                 |
Wine ABI + native Linux loader/ICD + media/audio backend
                 |
Kernel DRM/KMS / native GPU driver / PipeWire / portals
                 |
Wayland/XWayland/X11 + display/sound/peripheral policy
                 |
Diagnostics, reproducible tests, regression, rollback
```

Propositions de modules : wce-hw-inventory, wce-graphics-resolver, wce-shader-cache, wce-media-profile, wce-observe, wce-graphics-lab. Rust pour orchestration, persistance et contrôle, interfaces C ABI et isolées aux projets existants. Maintenir les briques amont C/C++ plutôt que reconstruire D3D, Vulkan ou codecs en Rust.

Résolution :
1. Détecter imports/chargements dynamiques et besoins déclarés ou observés ; profils d'application versionnés.
2. Inventorier GPU physique et driver réel, pas uniquement le loader ou l'API annoncée ; valider feature list + limits du backend candidat.
3. Sélectionner une paire épinglée Wine/DXVK/VKD3D, architecture et DLL compatibles ; établir le manifeste de capacités et les codecs/providers autorisés.
4. Préparer profil transactionnel, valider démarrage, device, opérations déterministes, scénarios, images, A/V, GPU/hôte et sécurité.
5. Si driver incapable : proposer mise à jour qualifiée ou route alternative qui satisfait le profil. Pas d'extension simulée, pas d'override de compatibilité global, pas de faux résultat pour logiciels/DRM/anti-triche.
6. Sur crash GPU/device lost : terminer proprement le profil affecté, sauvegarder les diagnostics expurgés, restaurer version connue ; aucune répétition indéfinie ni basculement de DLL pendant une session avec données modifiées.

Caches shader isolés/invalidés par tuple application, shader, architecture, bridge, driver, device UUID et pipeline cache UUID. Ne pas réutiliser des caches provenant d'un GPU ou d'une version incompatible. Mesurer démarrage froid/chaud, first shader stutter, frame time médiane/p95/p99, VRAM et RSS et énergie si mesures instrumentées. Ne pas déduire la performance GPU d'un test logiciel. Compiler les shader pipelines en arrière-plan seulement dans les limites CPU et quand l'application/le système l'autorise.

Pour jeux : compatibilité Proton/anti-triche dépend du support de l'éditeur, notamment EAC/BattlEye selon titre. Les titres bloqués restent bloqués ; aucun patch visant à désactiver des protections, faux hardware, contournement de test ou DRM. Proton est un banc de référence et certaines recettes (README proton_11.0) sont des candidats à étudier ; intégrer les composants nécessaires et leurs contraintes, pas supposer que tout Proton est un Wine généraliste.

## 8. Expériences réelles natives (R0.6-N, hors qualification Windows)

**Sonde :** WCE_R0.6_native_probe.py, SHA-256 b166734e084c97b7709f1571d1e89d1e2f2e06f7121ddaab21c28925683aed3a. Sortie brute : native_probe_results.json.

Environnement : Linux 6.18.64 x86-64, Python 3.12.16, FFmpeg 7.1.6-0+deb13u1. Aucun /dev/dri/renderD* visible et aucun ICD Vulkan/OpenCL trouvé dans les chemins usuels listés. Wine, rustc, cross-compilateur MinGW non utilisés. Pas de modification de la pile système, ni installation pilote.

```bash
python3 -m py_compile WCE_R0.6_native_probe.py
python3 WCE_R0.6_native_probe.py > native_probe_results.json
```

| ID | Observation réellement exécutée | Résultat |
|---|---|---|
| N01 | vkEnumerateInstanceVersion retourne 0 et 1.4.309 ; vkCreateInstance demandé en 1.0 retourne -9 (VK_ERROR_INCOMPATIBLE_DRIVER) | BLOQUÉ pour l'énumération GPU, aucun nombre de périphériques attesté |
| N02 | clGetPlatformIDs via libOpenCL.so.1 retourne -1001 (CL_PLATFORM_NOT_FOUND_KHR), nombre plateforme 0 | BLOQUÉ |
| N03 | EGL 1.5 surfaceless, contexte GLES, rendu logiciel demandé, llvmpipe LLVM 19.1.7, OpenGL ES 3.2 Mesa 25.0.7 | PASS : pbuffer 4×4, 64 octets RGBA identiques (demi-rouge / demi-bleu), glGetError 0 |
| N04 | 4 images de 16×16 RGB, octets synthétiques → FFV1 dans MKV → RGB24 | PASS : 3072/3072 octets identiques, SHA-256 15f7fc800dbc53e278451d9107447af937e65bc6dbe64c92aaf8f1be06053774 |
| N05 | 4096 échantillons PCM16 arbitraires de recette (mono, 48 kHz, pas de musique) → FLAC → PCM | PASS : 8192/8192 octets identiques, SHA-256 73f54235e50f4473f9fd8208b4e7f69d711c89a39026d85ac9b0e56ba7050231 |

N03 SHA-256 pixels : 06341afce585c3b4c410c811cc08e829dca1f6886713745e97fc3214cb06f225. La sonde retourne 0 s'il n'y a pas d'assertion fail, mais les capacités bloquées restent explicitement bloquées dans JSON. Vérifier chaque statut, ne pas interpréter le code de sortie comme certificat global.

La liaison Python ctypes est une sonde de laboratoire utilisant les loaders installés, pas une implémentation de contrat Windows ni un scanner complet de drivers. Seuls les chemins ICD courants sont recensés ; le loader peut utiliser d'autres chemins. Les tests média n'utilisent ni matériel GPU ni Media Foundation ni GStreamer. Le rendu CPU valide un petit scénario exact, pas OpenGL complet, et a été demandé volontairement sans utiliser Wayland/X11. Aucun test de sortie audio/micro, HDR, vidéo matérielle, jeu, logiciel CAO ni comparatif Windows n'a été réalisé.

## 9. Plan de qualification R1-G (non exécuté)

Tester sur Windows physique de référence légal et ArchiOS/Linux candidat, même machine en dual boot ou deux configurations équivalentes, même programme PE et entrées ; épingler versions, paramètres et matériel.

| ID | Scénario | Critère de sortie |
|---|---|---|
| G01 | Vulkan instance/device, ICD/features/limits, WoW64 et x64 | vrai inventaire ; seuils DXVK/VKD3D établis |
| G02 | DDraw / D3D8 / D3D9, device reset, fullscreen | pixels et états/erreurs attendus |
| G03 | D3D10/D3D11, feature levels, SM, formats, compute | création et échantillons fonctionnels |
| G04 | D3D11 deferred context, DXGI swapchain, shared handles | fences, timing, accès et cycle de vie |
| G05 | D3D12 queues, barriers, root sig, descriptors, PSO | aucune corruption, résultats et latence |
| G06 | D3D12 compute, advanced tiers, raytracing/mesh si exposés | capacités annoncées réellement utilisables |
| G07 | 9On12 / 11On12 et cross-API interop | pas de faux succès ; partage exact ou limitation |
| G08 | Native WGL/OpenGL, contexts, Vulkan Win32 et WSI | rendu/present et erreurs correctes |
| G09 | Wayland natif et XWayland, multi-moniteur, DPI, tablette | focus/fenêtre/entrées corrects |
| G10 | HDR/SDR, ICC, gamut, transfert, tonemapping | validation de chaque étage + écran, tolérances mesurées |
| G11 | DirectWrite/D2D/WIC/GDI, impression | fidélité UI, fonts et export |
| G12 | DXVA2 / D3D11 Video, decoder caps & surfaces | caméra vidéo de recette, formats et erreurs authentiques |
| G13 | Media Foundation Source Reader/Sink Writer | seek, timestamps, flush/finalize, fichier rouvert |
| G14 | DirectShow filtres/capture, GStreamer backend | A/V sync, seek, EOS, effets |
| G15 | VA-API/NVDEC/NVENC/Vulkan Video selon hardware | codecs/profils acceptés, mesure matériel vs CPU |
| G16 | WASAPI shared/exclusive, XAudio2, DirectSound | formats, clocks, xruns, latence, hotplug |
| G17 | OpenCL, buffers, kernels, extension interop | résultats numériques et erreurs comparés |
| G18 | CUDA/NVAPI, versions driver/runtime et interop | fonctions réellement disponibles, tests numériques |
| G19 | device lost, crash, cache shader, cold/warm | récupération bornée, version figée/rollback, logs |
| G20 | isolation GPU/media, capture et permissions | aucun accès indu, pas de secret dans traces |

Mesures R2, après G01–G20 ciblés : Photoshop/Creative Cloud (activation autorisée, document multicalque/ICC, export), AutoCAD/Revit/SolidWorks (modèle réel de recette et exactitude, fichiers, export, add-ins autorisés), montage (importer/transcoder/exporter, synchronisation, finalisation), jeux issus du catalogue autorisé (scène reproductible, FPS/frame-time), audio professionnel (latences, enregistrement de recette autorisé). Tester des versions précises, pas une marque entière. Aucune certification éditeur n'est revendiquée.

## 10. Sources documentaires sélectionnées

- [DXVK — releases](https://github.com/doitsujin/dxvk/releases), [v3.1](https://github.com/doitsujin/dxvk/tree/v3.1), [v2.7](https://github.com/doitsujin/dxvk/tree/v2.7)
- [VKD3D-Proton — releases et README v3.2](https://github.com/HansKristian-Work/vkd3d-proton/tree/v3.2)
- [Microsoft — niveaux hardware Direct3D](https://learn.microsoft.com/windows/win32/direct3d12/hardware-feature-levels)
- [Microsoft — D3D11On12](https://github.com/microsoft/D3D11On12), [D3D12TranslationLayer](https://github.com/microsoft/D3D12TranslationLayer)
- [Mesa RADV](https://docs.mesa3d.org/drivers/radv.html), [NVK](https://docs.mesa3d.org/drivers/nvk.html), [Zink](https://docs.mesa3d.org/drivers/zink.html), [LLVMpipe](https://docs.mesa3d.org/drivers/llvmpipe.html), [Rusticl](https://docs.mesa3d.org/rusticl.html)
- [Khronos Vulkan Loader](https://github.com/KhronosGroup/Vulkan-Loader), [OpenCL ICD Loader](https://github.com/KhronosGroup/OpenCL-ICD-Loader)
- [NVIDIA compatibilité CUDA](https://docs.nvidia.com/deploy/cuda-compatibility/latest/), [Video Codec SDK](https://docs.nvidia.com/video-technologies/video-codec-sdk/13.1/read-me/index.html), [DXVK-NVAPI](https://github.com/jp7677/dxvk-nvapi), [nvcuda Wine-Staging standalone](https://github.com/SveSop/nvcuda)
- [Microsoft — architecture Media Foundation](https://learn.microsoft.com/en-us/windows/win32/medfound/overview-of-the-media-foundation-architecture), [MFT](https://learn.microsoft.com/en-us/windows/win32/medfound/about-mfts), [D3D12 Video Encode](https://learn.microsoft.com/en-us/windows-hardware/drivers/display/video-encoding-d3d12)
- [GStreamer VA plugin](https://gstreamer.freedesktop.org/documentation/va/)
- [Microsoft WASAPI](https://learn.microsoft.com/en-us/windows/win32/coreaudio/wasapi), [PipeWire Pulse server](https://docs.pipewire.org/1.4/page_module_protocol_pulse.html), [FAudio](https://github.com/FNA-XNA/FAudio)
- [Wayland color management protocol](https://wayland.app/protocols/color-management-v1)
- [Steamworks — Proton](https://partner.steamgames.com/doc/steamhardware/proton)

## 11. Prochaines recherches

R0.7 : distribution candidate, noyau Linux, support matériel, démarrage/UEFI/Secure Boot, système immuable ou atomique, signatures, modules, sandbox, mises à jour et retour arrière. R0.8 : comparaison des projets complémentaires ; R0.9 : consolidation architecture. En parallèle préparer R1 matériel. La recherche d'ensemble reste ouverte.

## Annexe A — Inventaire des sources consultées

Les SHA de blob identifient les contenus récupérés, pas un engagement à utiliser les versions. Nombre de lignes calculé par split du texte ; les branches par défaut peuvent bouger. Les chemins non récupérés lors de l’audit initial sont exclus des conclusions.


Le total initial de 88 lectures sur 101 tentatives (48 Wine, 20 DXVK, 8 VKD3D-Proton, 12 autres) est issu du compte rendu de la session d'audit. Le journal détaillé initial des 101 tentatives n'a pas été conservé. Afin de ne pas inventer les SHA manquants, une **relecture de 63 chemins expressément cités** a été effectuée lors de l'archivage : 61 récupérations réussies, 2 non récupérées. Voir [inventaire reconstitué](source_inventory_reconstitue.json), qui indique le dépôt, le tag, le chemin, le SHA de blob et la référence lorsque disponibles. Les chemins sans tag sont des instantanés, non des versions de production. Les deux inventaires ne doivent pas être additionnés ni assimilés.

## Annexe B — Delta des fonctionnalités DXVK explicitement requises

Fichier [delta JSON](dxvk_required_features_delta.json) : extraction revalidée sur les deux tags; 39 → 51 appels, 12 ajouts, 0 retraits (comparaison du triplet macro/structure/feature). Les SHA de blob vérifiés sont `9a45f10ae2588ddbca9037e69cb32ed3e8cfe569` (v2.7) et `63d89d9d8f0390a2789d156522a68c474d98ceec` (v3.1).

| Structure | Fonctionnalité ajoutée | Ligne v3.1 |
|---|---|---:|
| core.features | fragmentStoresAndAtomics | 832 |
| core.features | samplerAnisotropy | 845 |
| core.features | shaderInt16 | 850 |
| vk11 | storageBuffer16BitAccess | 874 |
| vk12 | storageBuffer8BitAccess | 879 |
| vk12 | scalarBlockLayout | 897 |
| vk12 | shaderInt8 | 899 |
| vk13 | inlineUniformBlock | 906 |
| vk13 | computeFullSubgroups | 907 |
| vk13 | subgroupSizeControl | 914 |
| extDepthClipEnable | depthClipEnable | 932 |
| khrMaintenance6 | maintenance6 | 1036 |

La présence d'une déclaration requise n'est pas une mesure GPU et ne recense pas les autres conditions de compatibilité, limites, extensions ni les capacités optionnelles.
