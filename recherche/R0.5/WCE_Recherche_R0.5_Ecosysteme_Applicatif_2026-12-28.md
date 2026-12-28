# WCE — Recherche R0.5 : écosystème applicatif Windows
**Date : 28 décembre 2026 (Abidjan)**  
**Périmètre :** système d'exploitation Linux capable d'exécuter les logiciels Windows sans installation de Windows et sans machine virtuelle Windows en production. WCE est le nom provisoire du moteur de compatibilité, pas celui du système entier.

## 1. Synthèse décisionnelle

Cette étude prolonge R0.3 (synchronisation et fondations Wine/Linux) et R0.4 (architecture NT, ABI, PE, mémoire, sécurité, pilotes). Elle traite des dépendances de logiciels de bureau modernes et métier. Il ne suffit pas de démarrer un exécutable : une application doit installer, initialiser ses composants, sauvegarder, imprimer, fermer, mettre à jour et désinstaller correctement. Pour une application métier, une transaction qui échoue ou semble réussir sans persistance constitue un échec critique.

**Résultats constatés** :
- 56 lectures de fichiers réussies sur 61 tentatives, dont 41 fichiers Wine 11.0, 7 Wine 11.18 et 8 fichiers documentaires/de licence d'autres dépôts. Les références des lectures réussies et cinq chemins non récupérés sont en annexe. Un même chemin comparé sur deux versions compte comme deux lectures.
- Wine contient un socle COM/OLE/RPC, WMI, MSI, WinRT et ADO/ODBC exploitable comme point de départ, non comme preuve de conformité. Les suites Wine existantes peuvent accélérer la qualification.
- Obstacle structurel confirmé : cinq API GetCurrentPackage* retournent systématiquement APPMODEL_ERROR_NO_PACKAGE dans les deux tags examinés. LoadPackagedLibrary échoue également avec ce code. Extraire un MSIX n'est pas exécuter une application enregistrée.
- Obstacle pour les applications transactionnelles : Connection.BeginTrans, CommitTrans et RollbackTrans retournent E_NOTIMPL dans les deux tags.
- Wine Mono doit être traité comme un remplacement partiel du .NET Framework historique, non comme un remplacement générique du .NET moderne/WPF. Les runtimes Windows et Linux sont différents.
- WebView2 est un moteur intégré avec contrats COM et garanties de séparation des processus ; ni Chromium Linux ni Wine Gecko ne sont des remplaçants binaires immédiats.
- Le prototype original de précontrôle Python passe 20 tests synthétiques. Aucun lancement Windows, aucun package réel, aucune validation de signature ni aucune certification de sécurité ou de compatibilité.

**Décisions proposées (à ratifier)** : maintenir une version Wine stable épinglée avec qualification séparée des nouvelles versions ; développer principalement en Rust le plan de contrôle WCE et non réécrire les DLL Windows historiques ; placer les transactions MSI et ADO, les runtimes et l'identité de package parmi les chantiers prioritaires. Aucun contournement des activations, licences, DRM, anti-triche ou signatures.

## 2. Méthodologie et niveaux de preuve

- A : documentation officielle ou README d'un projet (contrat annoncé).
- B : lecture de code tagué, lignes, SHA de blob et tests amont identifiés (preuve statique).
- C : expérience locale sur données synthétiques (preuve limitée au prototype).
- D : mesure sur Wine réel et comparaison sur Windows de référence, à réaliser en R1.
- E : application réelle, version et scénarios utilisateur, à réaliser en R2.

Les pourcentages de déclarations stub ne sont pas des taux de compatibilité : alias, forwards, entrées ordinales, exports hérités, code partiel, méthodes COM non exportées et fonctions qui renvoient des erreurs rendent une telle extrapolation invalide. Les sources de branche par défaut sont des instantanés identifiés par leur SHA de blob ; elles ne constituent pas un choix de version de production. La comparaison 11.0/11.18 est ciblée, pas une affirmation sur toutes les versions de Wine ni une recherche exhaustive de leurs changements.

## 3. COM, DCOM, RPC, OLE et automatisation

### 3.1 Contrats et éléments présents

Le modèle COM organise l'activation de classes CLSID, les interfaces IID, IUnknown, les compteurs de références, les appartements STA/MTA, l'accès au registre et l'activation par manifeste. Les appels trans-apartements reposent sur des proxies, des stubs, le marshaling et les messages de thread ; les appels interprocessus passent par RPC. L'automatisation OLE/IDispatch implique BSTR, VARIANT, SAFEARRAY, type libraries, presse-papiers et objets incorporés. DCOM ajoute activation et authentification distantes ; pas d'ouverture réseau automatique.

Preuves (Wine 11.0) :
- combase/combase.c, 1726–1752, 1923–1966, 2844 : CoCreateInstance, CoCreateInstanceEx, CoGetClassObject et CoInitializeEx ont des corps. apartment.c, 361–398 : construction d'appartements et distinction MTA/STA.
- rpcrt4/rpc_binding.c, 438–530 : création des chaînes de binding RPC. Ne prouve pas chaque protocole ni l'authentification DCOM.
- ole32/ole2.c, 159 et 2459 : OleInitialize/OleCreate. oleaut32/variant.c, 627, 940, 966 : gestion et conversion VARIANT.
- suites sources : ole32/tests/compobj.c, rpcrt4/tests/rpc.c, combase/tests/roapi.c. Leur présence ne signifie pas qu'elles ont été exécutées ici.

### 3.2 Comptage reproductible des déclarations exportées

Convention : ligne non commentée commençant par @ ou un nombre suivi d'un espace. Stub explicite : même préfixe suivi du mot stub. Autre = total - stub explicite, aucun présupposé d'implémentation complète.

| DLL (Wine 11.0) | Déclarations | Stub explicite | Autres |
|---|---:|---:|---:|
| combase | 355 | 165 | 190 |
| ole32 | 302 | 32 | 270 |
| rpcrt4 | 532 | 214 | 318 |
| oleaut32 | 418 | 27 | 391 |
| mscoree | 118 | 70 | 48 |
| msi | 296 | 29 | 267 |
| kernelbase | 1432 | 70 | 1362 |
| windows.applicationmodel | 3 | 0 | 3 |
| wbemprox | 4 | 0 | 4 |

Wine 11.18, combase : 355 déclarations, 163 stubs explicites, 192 autres. Les deux entrées retirées du groupe stub : CoRegisterActivationFilter et RoFailFastWithErrorContext. En examinant leurs corps dans 11.18, combase.c 3563–3568 retourne E_NOTIMPL pour la première ; roapi.c 636–640 déclenche RaiseFailFastException pour la seconde, sans établir la fidélité du contexte d'erreur. Le simple passage d'une déclaration à un corps de fonction ne prouve donc pas l'amélioration fonctionnelle.

**Plan WCE** : réutiliser l'amont ; profiler COM local, activer les traces CLSID/IID et HRESULT ponctuellement ; enumerer les vues du registre 32/64 bits ; définir un espace d'installation partagé uniquement pour une suite nécessitant des composants COM ou add-ins communs ; conserver STA et MTA, erreurs, ordre d'événements et réentrance ; isoler les communications réseau ; tests cross-process et cross-bitness ; pas de DCOM distant par défaut. Correctifs de sémantique en amont, pas de faux S_OK.

## 4. .NET historique, .NET moderne, WinForms et WPF

### 4.1 Ce qu'il ne faut pas confondre

| Famille | Dépendances | Route envisagée |
|---|---|---|
| .NET Framework CLR 2/4, bibliothèques historiques | mscoree, GAC, Fusion, registre, assemblies COM | Wine Mono en premier selon profil ; runtime Microsoft uniquement si autorisé et qualifié |
| .NET moderne framework-dependent | hostfxr/hostpolicy, runtimeconfig, runtime exact et OS/ABI | runtime Windows dans Wine pour l'app Windows |
| .NET moderne self-contained/single-file | runtime potentiellement embarqué, dépendances natives | analyser le bundle et exécuter le binaire Windows dans Wine, pas supposer un runtime Linux |
| WinForms et WPF | bibliothèques Desktop, Win32, COM, GDI/DirectX selon l'app | qualification dédiée de chaque combinaison |
| Application réellement multiplateforme | package Linux officiel, API compatibles | chemin Linux natif distinct, si fourni/autorisable |

Wine Mono README (instantané main) précise son objectif de remplacement du Framework 4.8.1 et antérieur avec mscoree de Wine. Ce n'est pas une garantie de couverture. WineHQ maintient le projet Mono amont depuis 2024. Wine Mono n'est pas identique au Mono moderne inclus dans dotnet/runtime. La documentation WPF précise que WPF reste Windows-only malgré l'ouverture du code et le .NET multiplateforme.

Code Wine 11.0 :
- mscoree/mscoree_main.c, 550, 687 : CorBindToRuntimeEx et CLRCreateInstance.
- mscoree/metahost.c, 163–257 : load_mono et recherche de fonctions ; 410, 1131–1174 : hôte et métadonnées de runtime.
- mscoree/assembly.c, 103–152 : lecture des métadonnées CLR et en-têtes PE.
- mscoree/tests/mscoree.c : tests conditionnels selon la présence de Mono, d'où nécessité de maîtriser l'environnement.

### 4.2 Résolveur proposé

1. Lire imports PE, répertoire CLR, configuration .exe.config historique (supportedRuntime), manifestes, *.runtimeconfig.json, *.deps.json, présence de hostfxr/coreclr et composants natifs. Ces signaux ne suffisent pas à déterminer tous les chargements dynamiques.
2. Résoudre la famille/architecture exacte : VC++ historique, VC++ v14, Framework ou Desktop Runtime moderne, additionnels autorisés. Ne pas installer tous les runtimes à l'aveugle.
3. Utiliser source authentifiée, checksum, version, conditions de distribution, SBOM et profil verrouillé. Installer en prefix isolé, sans accès général aux documents.
4. Vérifier la version et les fonctions après installation : CLR, P/Invoke, GC, COM interop, UI, DI, ressources, culture, SSL et fichiers.
5. Gérer des coexistences incompatibles par profil ; éviter d'écraser globalement le Framework, les DLL systèmes ou l'enregistrement COM.

Un binaire .NET Windows sans fichier de configuration externe peut avoir un bundle interne. Un tfm qui ne contient pas "-windows" ne prouve pas l'indépendance OS (P/Invoke, runtime-specific assets, COM). Le précontrôle actuel ne lit aucun PE, aucune DLL ni les métadonnées CLR, et ne diagnostique pas une application sans runtimeconfig externe.

## 5. WinRT, UWP, MSIX, APPX, Windows App SDK

### 5.1 Audit : distinction API exportée / implémentée

Wine 11.0 combase/roapi.c, 43–118 : recherche d'une classe dans le contexte d'activation puis dans le registre ; 147–206 : RoGetActivationFactory charge la bibliothèque, cherche DllGetActivationFactory et interroge l'interface ; la fonction comporte un avertissement semi-stub. RoGetParameterizedTypeInstanceIID (211–218) renvoie E_NOTIMPL. Ceci démontre un mécanisme d'activation partiel, pas un environnement WinRT complet.

| Fonction | Wine 11.0 | Wine 11.18 |
|---|---|---|
| GetCurrentPackageFamilyName | version.c 1562–1566 : NO_PACKAGE | 1561–1565 : NO_PACKAGE |
| GetCurrentPackageFullName | 1572–1576 : NO_PACKAGE | 1571–1575 : NO_PACKAGE |
| GetCurrentPackageId | 1582–1586 : NO_PACKAGE | 1581–1585 : NO_PACKAGE |
| GetCurrentPackageInfo | 1591–1595 : NO_PACKAGE | 1590–1594 : NO_PACKAGE |
| GetCurrentPackagePath | 1600–1604 : NO_PACKAGE | 1599–1603 : NO_PACKAGE |
| LoadPackagedLibrary | loader.c 580–585 : NULL + NO_PACKAGE | 590–595 : NULL + NO_PACKAGE |

NO_PACKAGE est la forme abrégée ici de APPMODEL_ERROR_NO_PACKAGE. D'après Microsoft c'est le résultat légitime d'un processus non packagé ; renvoyer ce résultat pour tous les processus ne peut satisfaire un appel qui exige réellement une identité.

windows.applicationmodel/package.c : même blob aux deux tags (5d5518848ed7b1829d0a23050d5daa2f3cf520d5), 32 lignes contenant exactement return E_NOTIMPL;. package_statics_get_Current (499–514) alloue un objet IPackage et retourne S_OK, mais plusieurs opérations des interfaces de stockage sont stubs (196–260). Ceci ne prouve pas l'existence d'une identité correcte ni d'un dépôt de packages.

Cinq chemins de recherche non récupérés (404) sont consignés dans l'annexe. Un 404 sur un chemin deviné ne prouve pas l'absence globale d'une fonctionnalité ; seule la constatation sur les fonctions lues soutient le diagnostic.

### 5.2 Réutilisation de Microsoft MSIX SDK

Le dépôt microsoft/msix-packaging offre une bibliothèque Linux de lecture/écriture de packages dont l'API est un sous-ensemble de appxpackaging.dll. Le fichier LICENSE récupéré est MIT. MSIXCore est un client pour anciens Windows compatibles, pas un runtime Linux. À conserver : format, lecteurs, validation, exemples/tests de packaging. À évaluer en laboratoire : compilation, couverture des signatures/certificats, block maps, bundles, ressources et cas limites. Le SDK n'a pas été compilé ni exécuté ici.

### 5.3 Nouveau sous-système proposé : WCE Package Runtime

**Étape M0** : analyser sans extraction ni exécution ; relever l'identité, les dépendances, le niveau de confiance déclaré, l'architecture, les versions. Détecter signatures, valider réellement la chaîne et l'intégrité avant installation ; pas d'équivalence entre présence et validité.
**M1** : installer les fichiers immuables dans un magasin adressé par contenu ; état et données par utilisateur séparés ; journal transactionnel, résolution de dépendances/frameworks/ressources, rollback.
**M2** : créer catalogue d'identités et graphes de packages cohérents au niveau processus, génération de noms et SIDs conforme, enregistrement des activations WinRT et COM, chemins et charger des bibliothèques de packages sans traverser d'autres profils. Apporter les correctifs Wine nécessaires (éviter une couche de faux retours).
**M3** : applications Win32 packagées, identité et associations, protocoles, notifications ; tester d'abord les applications full trust sans donner de privilèges Linux supplémentaires.
**M4** : AppContainer/UWP, capacité par capacité, avec primitives Linux, portail vers les ressources, stockage et cycle de vie, processus d'arrière-plan et notifications, refus par défaut. La sémantique Windows de capacité et l'isolement Linux sont deux couches distinctes à vérifier.
**M5** : Windows App SDK/WinUI 3, y compris les applications non packagées qui utilisent le Bootstrapper et les frameworks MSIX dynamiques ; qualification du graphe runtime.
**M6** : Store, licences, services cloud et API propriétaires : uniquement services autorisés et pris en charge, sans émulation frauduleuse d'identité ni contournement de DRM. Pas de promesse d'accès au Store officiel.

MSIX (format) n'est pas synonyme d'UWP (modèle d'application). Un Win32 repackagé peut être full trust ; UWP s'exécute dans AppContainer. Les packages MSIX ne sont pas des VM et ne fournissent pas eux-mêmes les API Windows.

## 6. WebView2, navigateur embarqué et identité

Microsoft documente un runtime Windows installé séparément et des modes Evergreen / Fixed Version. WebView2 repose sur un groupe de processus navigateur, rendu et auxiliaires, avec dossiers de données utilisateurs et événements d'environnement. Le runtime WebView2 n'est pas le simple navigateur Edge Linux ; Wine Gecko/mshtml visent une autre famille d'API.

Deux routes expérimentales, sans prétendre qu'elles fonctionnent déjà :
- W1 : installer le runtime WebView2 Windows officiel dans le prefix Windows qualifié, avec architecture adéquate, sandbox active, tests initialisation, navigation, événement, rendu, cookies/stockage, IPC et authentification légitime. Aucune option de désactivation de sandbox comme solution de production. Evergreen pour les correctifs ; Fixed Version uniquement pour la reproductibilité si la licence et la politique de mises à jour le permettent.
- W2 : étude de faisabilité d'un adaptateur COM ICoreWebView2 vers Chromium/CEF Linux isolé, implémentation indépendante des contrats publics et tests différentiels. Inclure marshal des callbacks COM, contrôleur fenêtre/composition, focus, redimensionnement, DPI, événements asynchrones, navigation, échanges web/app, permissions, téléchargements, dossiers de données, politiques et certificats. Le rendu HTML seul ne valide pas le contrat. Aucune promesse de substitution à toutes les extensions et fonctions Microsoft. Priorité W1, décision sur W2 après mesures.

Un blocage d'authentification/licence doit être explicite ; les données de cookies et jetons ne doivent pas figurer dans les traces. La compatibilité d'un navigateur embarqué ne se déduit pas de la compatibilité d'un exécutable Chromium.

## 7. Installation MSI, services, WMI, ADO/ODBC et logiciels métier

### 7.1 MSI & services

Wine msi/msi.c 228 : MsiInstallProductW ; action.c 5863, 6032 et 7700–7757 : installation et démarrage de services, classes COM, fichiers, actions inverses. custom.c 764 et suivantes : chemin d'actions personnalisées DLL. services.c 138–163 : état, comptes et dépendances de service dans le registre ; 1154 : démarrage.
Le moteur WCE doit préserver le moteur MSI de Wine, mais ajouter une frontière de sécurité et une transaction externe : snapshot avant installation, capture des changements, stratégie de rollback, reprise après crash, journal, confirmation des actions à fort impact. La documentation Microsoft précise que les custom actions demandent une préparation de rollback par l'auteur ; ne pas supposer que chaque action est inversible. Le snapshot du prefix ne répare pas un enjeu réseau ou une modification externe ; les accès externes doivent être bloqués ou explicitement gouvernés. Les services Windows sont des processus du profile, pas des services root Linux.

### 7.2 WMI

Wine wbemprox/services.c 703–718 implémente ExecQuery et vérifie le langage WQL ; 721–742 : requête asynchrone et rappel. builtin.c 4932–4946 contient des classes comme Win32_OperatingSystem, Win32_Process, Win32_Processor, Win32_VideoController. tests/query.c est une base de test. La présence des classes ne prouve pas toutes les propriétés, méthodes, permissions ou opérations distantes.
Créer des fournisseurs WMI fondés sur les ressources Linux réellement exposées au profil, avec projection stable des données nécessaires, pas d'identité inventée pour tromper une licence. Isoler WMI distante, respecter la confidentialité des identifiants machine et tester erreurs, requêtes et valeurs cohérentes.

### 7.3 ADO, OLE DB et ODBC

- Wine odbc32/proxyodbc.c 1469–1490 et 6021–6031 : sélection des fonctions Win32 ou appel vers le côté Unix. odbc32/unixlib.c 168–175 : chargement libodbc et résolution symboles ; 199–200 : SQLConnect/SQLConnectW.
- Wine msado15/connection.c (11.0, 384–434) : Connection.Open utilise IDataInitialize/IDBInitialize et crée la session ; un TODO (404–406) signale que les paramètres séparés utilisateur/mot de passe ne sont pas gérés dans ce chemin ; ne pas déduire que toutes les authentifications échouent. Execute (311–363) est marqué semi-stub.
- **Trois transactions ADO sont des stubs confirmés** : BeginTrans (366–370), CommitTrans (372–376), RollbackTrans (378–382), Wine 11.0. En 11.18 les mêmes corps à 369–385 retournent E_NOTIMPL. Un logiciel comptable peut donc échouer malgré une ouverture de connexion.
- Proposition WCE : provider ODBC natif Linux qualifié et sandboxé, correspondance DSN et Unicode, architecture x86/x64, opérations paramétrées, gestion correcte des types, transactions réellement persistantes et rollback mesuré, erreurs en cas d'indisponibilité. OLE DB et ADO requièrent leurs contrats COM ; ODBC ne les remplace pas automatiquement. Étudier les providers open source compatibles, tester sur une base jetable, pas sur les données réelles d'une entreprise. Les identifiants restent dans un coffre/portail et n'apparaissent pas dans les journaux.

### 7.4 Cibles professionnelles à qualifier

| Cible de laboratoire | Scénario minimum | Gate déterminante |
|---|---|---|
| App native Win32 simple et installateur MSI synthétique | installer, COM, modifier, enregistrer, désinstaller, rollback | R1-A01-06 |
| App .NET Framework historique et WinForms synthétique | démarrage, formulaires, COM, P/Invoke, sauvegarde | R1-A07 |
| App WPF/.NET moderne synthétique | processus, pixels/UI, saisie, DPI, fichier, impression | R1-A08-09 |
| Client ODBC/ADO de comptabilité synthétique | lecture/écriture, commit/rollback, panne, doublon | R1-A10-11 |
| App WebView2 de recette | initialisation, événements, navigation, session, confinement | R1-A12 |
| MSIX Win32 full trust de recette | identité, dépendances, MAJ, rollback, activation | R1-A13-15 |
| UWP/WinUI 3 de recette | stockage, capacités refusées/autorisées, cycle de vie | R1-A16-17 |
| Word/Excel/PowerPoint version précise légalement acquise | ODT ou installeur officiel, activation normale, fichiers, formules/macros autorisées, add-ins, impression, mise à jour | R2, versions séparées |
| Photoshop/Creative Cloud version précise légalement acquise | installation officielle, activation normale, document multicouche, rendu GPU, export, couleurs, plugins | R2, dépend de R0.6 |
| ERP/CAO logiciels autorisés choisis avec l'utilisateur | qualification des workflows réels et intégrité des données | R2 |

Microsoft 365 desktop et Adobe Creative Cloud sont officiellement supportés sur des plateformes listées par leurs éditeurs ; Linux n'est pas présenté comme une plateforme desktop supportée dans les pages consultées. WCE doit produire sa propre preuve, pas présenter une compatibilité officielle ou faire passer les versions web pour les binaires Windows. Aucun taux annoncé.

## 8. Architecture WCE consolidée (proposition)

```
Installer / Explorateur / Menu applicatif
          |
          v
WCE Preflight (PE, MSI, MSIX, manifests, runtimes, signaux dynamiques)
          |
          v
Policy + Compatibility Catalog -> plan versionné + consentement
          |
          v
Dependency Resolver (VC++, Framework, Desktop, WebView2, providers...)
          |
          v
Transactional Installer -> snapshot prefix + sources vérifiées
          |
          v
Package Runtime / Profile Manager / Service Policy / Portals
          |
          v
Wine upstream (COM, RPC, OLE, WMI, MSI, .NET bridges, WinRT, NT)
          |
          v
Linux confinement + native drivers + graphics / media (R0.6)
          |
          v
Diagnostics -> qualification -> versioned recipe -> rollback
```

Composants contrôleur proposés en Rust : wce-preflight, wce-resolver, wce-package-db, wce-installer, wce-service-policy, wce-launcher, wce-diagnostics, wce-catalog. Les DLL Wine restent principalement dans leurs langages amont ; les bibliothèques SDK peuvent être appelées via une frontière C soigneusement contrôlée. Ne pas dupliquer Wine ou remplacer COM/CLR juste pour écrire tout en Rust.

Chaque profil : architecture, version Wine, canal, version OS exposée, dépendances exactes, source/hash, version de schéma, stratégie d'isolement, capabilities, overrides autorisés, logs expurgés, résultat de certification/scénarios, mises à jour et retour. Une bibliothèque binaire partagée peut être lue en commun si immuable et qualifiée, pas un prefix unique pour toutes les applications. Une suite (Office + modules add-ins) peut nécessiter un profil partagé explicite.

États de catalogue : inconnu / analyse seulement / bloqué / expérimental / qualifié pour scénarios et versions précises / régression. Le mot "compatible" n'est accordé qu'avec critères et preuves. Les décisions utilisateur restent claires : dépendance manquante, pas une permission Linux générale ou un faux résultat.

## 9. Expérience locale C — WCE Preflight

Fichier : WCE_R0.5_preflight.py. Python 3.12.16, Linux x86-64 6.18.64. Python sert à cette expérimentation rapide ; choix de Rust proposé pour le composant de production à concevoir.

Le script ouvre un ZIP MSIX/APPX simple, lit uniquement le manifeste UTF-8 (pas d'extraction) et relève identité déclarée, dépendances, applications, signaux de trust/behavior, présence de signature. Une signature factice présente est explicitement NON vérifiée. Le runtimeconfig JSON externe est analysé pour les noms/version de frameworks, la famille Desktop Windows, les indications de modèle de déploiement. Toutes les réponses signalent exécution non testée et installation non autorisée. Autres fichiers : revue manuelle.

Garde-fous de prototype : lecture de métadonnées bornée à 1 MiB, limite de 512 MiB pour l'archive et 20 000 entrées après ouverture, rejet de chemins manifestement dangereux, doublons de casse, liens symboliques, archive chiffrée, XML DTD/entity, JSON à clés répétées. Ces contrôles ne constituent pas un parseur renforcé ou un validateur de schéma, de bloc/signature, de chemin Windows complet ni une sandbox contre tout déni de service (l'annuaire ZIP est lu avant la vérification de nombre d'entrées). Ne pas donner ce prototype comme outil sécurisé de production ; l'utiliser seulement sur fixtures et données de confiance. Bundles, MSIX chiffrés, manifestes UTF-16, autres namespaces et runtimeconfigs embarqués restent hors périmètre. Ne déduit pas la disponibilité d'un runtime ou d'un composant à partir du seul signal.

Commandes exécutées :
```
python3 -m py_compile WCE_R0.5_preflight.py
python3 WCE_R0.5_preflight.py --self-test
```

20/20 tests unitaires réussis (fixtures artificielles) : appcontainer, déclarations de confiance contradictoires, application desktop, signature présente non vérifiée, tentative de traversée, chemin absolu Windows, doublon de casse, absence de manifeste, DTD, taille, identité incomplète, XML invalide, Desktop runtime, runtime Core non prouvé natif, frameworks embarqués déclarés, framework invalide, clés dupliquées JSON, tfm Windows, format inconnu, aucune autorisation d'installation/exécution. Durée observée : 0,017 s. SHA-256 : 9820597b78e51294014be6791d1fdc2bf41cc09a076cf2fa23c72f4ddb989d3f.

Preuve limitée à l'analyse de fixtures. Ni Wine, ni dotnet, ni MinGW, ni rustc n'ont été détectés via command -v dans cet environnement. Aucun MSI/MSIX officiel installé, aucun programme Windows lancé, aucune application certifiée.

## 10. Campagne R1-A à exécuter sur références réelles

Préparer un Windows légal de référence physique pour oracle de comportement et un Linux candidat sur matériel comparable. Windows n'est jamais requis à l'exécution utilisateur. Épingler versions, binaires tests, licences, architecture, GPU, locale, baseline, hashes. Comparer HRESULT, valeurs, événements, temps et effets observables ; enregistrer traces et raisons de non-support. Toute différence fonctionnelle critique, corruption de données ou accès non autorisé = échec du scénario, pas de compensation par la performance. Aucun test ci-dessous n'a été exécuté.

| ID | Test | Critère essentiel |
|---|---|---|
| A01 | COM activation in-process, class not registered, QI/refcounts | résultats et durée de vie cohérents |
| A02 | STA/MTA, marshaling, appels inter-thread/process, réentrance | pas de deadlock, ordre/erreurs attendus |
| A03 | RPC local et TCP autorisé, annulation, authentification | appel/résultat autorisés, échec des accès interdits |
| A04 | OLE Automation, VARIANT, SAFEARRAY, BSTR, clipboard | données/encodages exacts, interop |
| A05 | MSI install/repair/upgrade/uninstall/custom action | fichiers, registre, raccourcis et retour à l'état initial |
| A06 | services, dépendances, crash, rollback | aucun service orphelin/accès root |
| A07 | Framework CLR2/4, WinForms, GAC et COM | chargement, exceptions et sauvegarde corrects |
| A08 | .NET moderne framework-dependent + Desktop | version résolue sans collision |
| A09 | WPF / self-contained / single-file | exécution, UI, rendu, persistance |
| A10 | WMI WQL, propriétés, providers | valeurs et refus cohérents |
| A11 | ADO/OLE DB/ODBC, types, commit/rollback et panne | aucune perte/corruption/double écriture |
| A12 | WebView2 Evergreen/Fixed, événements, profil, confinement | navigation et sécurité intactes |
| A13 | MSIX lecture, signature valide/invalide, dépendances | rejet non valide, plan déterministe |
| A14 | package identity Win32, graphe, LoadPackagedLibrary | nom, ID, chemin et erreurs conformes |
| A15 | MSIX mise à jour, rollback, désinstallation | état isolé et atomique |
| A16 | WinRT activation, événements, stockage/capacités AppContainer | absence d'accès non accordé |
| A17 | Windows App SDK et WinUI3 packagé/non packagé | initialisation framework dynamique, UI |
| A18 | cloisonnement de deux préfixes, secrets, IPC, réseau | aucune fuite d'identité, données ou privilèges |

Ordre conseillé (non encore décidé par l'utilisateur) :
- P0 : A01–A11, contrats d'installation et intégrité métier, sécurité et traces dès le départ. A13–A14 tôt en tant que preuve de faisabilité package identity.
- P1 : A12, A15–A17 pour logiciels modernes, puis amélioration selon les blocages mesurés. A18 est transversal à tous les lots.
- R2 : scénarios réels ciblés, avec autorisation et accès aux installateurs. Au moins un cycle installation/démarrage/usage/sauvegarde/redémarrage/mise à jour/désinstallation, comparé à Windows.

## 11. Sources documentaires principales (consultées le 28/12/2026)

- [Microsoft — modèles de threads COM+](https://learn.microsoft.com/en-us/windows/win32/cossdk/com--threading-models)
- [Microsoft — WPF](https://learn.microsoft.com/en-us/dotnet/desktop-wpf/overview/index)
- [Microsoft — publication .NET single-file](https://learn.microsoft.com/en-us/dotnet/core/deploying/single-file/overview)
- [WineHQ — reprise du projet Mono](https://www.winehq.org/news/2024091701)
- [Microsoft — redistribuables Visual C++](https://learn.microsoft.com/cpp/windows/latest-supported-vc-redist)
- [Microsoft — MSIX overview](https://learn.microsoft.com/en-us/windows/msix/overview)
- [Microsoft — containerisation MSIX](https://learn.microsoft.com/en-us/windows/msix/msix-containerization-overview)
- [Microsoft — SDK MSIX sous Linux](https://learn.microsoft.com/en-us/windows/msix/msix-sdk/msix-linux)
- [Microsoft — GetCurrentPackageFullName](https://learn.microsoft.com/windows/win32/api/appmodel/nf-appmodel-getcurrentpackagefullname)
- [Microsoft — RoGetActivationFactory](https://learn.microsoft.com/en-us/windows/win32/api/roapi/nf-roapi-rogetactivationfactory)
- [Microsoft — Windows App SDK pour apps non packagées](https://learn.microsoft.com/en-us/windows/apps/windows-app-sdk/deploy-unpackaged-apps)
- [Microsoft — présentation WebView2](https://learn.microsoft.com/microsoft-edge/webview2/)
- [Microsoft — distribution WebView2](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/distribution)
- [Microsoft — processus WebView2](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/process-model)
- [Microsoft — architecture WMI](https://learn.microsoft.com/windows/win32/wmisdk/wmi-architecture)
- [Microsoft — rollback MSI](https://learn.microsoft.com/en-us/windows/win32/msi/rollback-installation)
- [Microsoft — configuration Microsoft 365](https://support.microsoft.com/en-us/office/system-requirements/system-requirements-for-microsoft-365-for-home-use)
- [Microsoft — ODT](https://learn.microsoft.com/microsoft-365/education/deploy/deploy-office-365)
- [Adobe — Photoshop, configuration requise](https://helpx.adobe.com/fr/photoshop/desktop/get-started/technical-requirements-installation/adobe-photoshop-on-desktop-technical-requirements.html)
- [Adobe — Creative Cloud, configuration requise](https://helpx.adobe.com/africa/download-install/apps/system-requirements/creative-cloud-requirements.html)

## 12. Suite du programme de recherche

R0.5 : étude documentaire/code et prototype limité terminés. La qualification réelle des composants reste ouverte, et dépend de R1. R0.6 : Direct3D 8/9/10/11/12, DXVK, VKD3D/VKD3D-Proton, WineD3D, OpenGL/Vulkan/Mesa/NVIDIA, Wayland/X11, audio PipeWire, Media Foundation/DirectShow, codecs, HDR, couleurs, GPU professionnels et mesures. R0.7 : distribution, noyau, sécurité, mises à jour et matériels. R0.8 : projets complémentaires ; R0.9 : architecture consolidée. La recherche complète n'est pas encore terminée.

## Annexe A — Inventaire de sources lues

Un SHA de blob identifie le contenu exact lu ; le lien de branche peut évoluer. Nombre de lignes = découpage par saut de ligne incluant potentiellement la dernière ligne vide. Les fichiers sources ne sont pas reproduits ici.

| Fichier et référence | SHA du blob | Lignes |
|---|---|---:|
| [wine-mirror/wine · wine-11.0 · dlls/combase/combase.c](https://github.com/wine-mirror/wine/blob/wine-11.0/dlls/combase/combase.c) | `34a9a42dc2a7992f026caa8df8929845f0a0fc95` | 3467 |
| [wine-mirror/wine · wine-11.0 · dlls/combase/apartment.c](https://github.com/wine-mirror/wine/blob/wine-11.0/dlls/combase/apartment.c) | `85e06a6fd57f3c6553a38f13d777f2e7c76beb1a` | 1322 |
| [wine-mirror/wine · wine-11.0 · dlls/ole32/ole2.c](https://github.com/wine-mirror/wine/blob/wine-11.0/dlls/ole32/ole2.c) | `b37b5b0e387e3ee81ea62ce39892f6693e2d81d2` | 3171 |
| [wine-mirror/wine · wine-11.0 · dlls/rpcrt4/rpc_binding.c](https://github.com/wine-mirror/wine/blob/wine-11.0/dlls/rpcrt4/rpc_binding.c) | `d4e35bdf11628348d55070f8d4d941312328e8d9` | 1982 |
| [wine-mirror/wine · wine-11.0 · dlls/oleaut32/variant.c](https://github.com/wine-mirror/wine/blob/wine-11.0/dlls/oleaut32/variant.c) | `48851ba05ec55179ab2f4c3fcca698394bd642c0` | 5994 |
| [wine-mirror/wine · wine-11.0 · dlls/mscoree/mscoree_main.c](https://github.com/wine-mirror/wine/blob/wine-11.0/dlls/mscoree/mscoree_main.c) | `2b9f78a39556db71b2b7ee92c4350e0f1dd3ed6e` | 1026 |
| [wine-mirror/wine · wine-11.0 · dlls/mscoree/metahost.c](https://github.com/wine-mirror/wine/blob/wine-11.0/dlls/mscoree/metahost.c) | `0e34d7388a0fbf327dc29cbad4695f3c0ce4e319` | 2021 |
| [wine-mirror/wine · wine-11.0 · dlls/mscoree/assembly.c](https://github.com/wine-mirror/wine/blob/wine-11.0/dlls/mscoree/assembly.c) | `e361270a89b4cc2982ccd67defeeaaf13012bfd0` | 316 |
| [wine-mirror/wine · wine-11.0 · dlls/wbemprox/services.c](https://github.com/wine-mirror/wine/blob/wine-11.0/dlls/wbemprox/services.c) | `3b55a534de9127c4e038b6d2e048e0117a00bcfd` | 1281 |
| [wine-mirror/wine · wine-11.0 · dlls/wbemprox/builtin.c](https://github.com/wine-mirror/wine/blob/wine-11.0/dlls/wbemprox/builtin.c) | `f79c0f7b2b1004bbe29a6cc0eb5318fda4e571ad` | 5094 |
| [wine-mirror/wine · wine-11.0 · dlls/windows.applicationmodel/main.c](https://github.com/wine-mirror/wine/blob/wine-11.0/dlls/windows.applicationmodel/main.c) | `5d1e4e2a0eec6fbd2c2cfad6e6ed19f49ac00078` | 49 |
| [wine-mirror/wine · wine-11.0 · dlls/combase/roapi.c](https://github.com/wine-mirror/wine/blob/wine-11.0/dlls/combase/roapi.c) | `a88181ada9b70586feb25b6621899ace3197dce1` | 591 |
| [wine-mirror/wine · wine-11.0 · dlls/msi/msi.c](https://github.com/wine-mirror/wine/blob/wine-11.0/dlls/msi/msi.c) | `6edee9c81852f867a6029c3c7e0325f493ff8ecc` | 4375 |
| [wine-mirror/wine · wine-11.0 · dlls/msi/action.c](https://github.com/wine-mirror/wine/blob/wine-11.0/dlls/msi/action.c) | `f750b875d6b2cab8205ded7385635074bbb94caa` | 8005 |
| [wine-mirror/wine · wine-11.0 · dlls/msi/custom.c](https://github.com/wine-mirror/wine/blob/wine-11.0/dlls/msi/custom.c) | `54e1897a2c5bc59db7c75a1b5d67a77d1d28265b` | 1649 |
| [wine-mirror/wine · wine-11.0 · programs/services/services.c](https://github.com/wine-mirror/wine/blob/wine-11.0/programs/services/services.c) | `dff3cd60040e9bbbf03ae0e3f1d91a44c1704d61` | 1338 |
| [wine-mirror/wine · wine-11.0 · dlls/kernelbase/kernelbase.spec](https://github.com/wine-mirror/wine/blob/wine-11.0/dlls/kernelbase/kernelbase.spec) | `28c5376e4cd90c32485a3cdc3fee7c00362dfab6` | 1832 |
| [wine-mirror/wine · wine-11.0 · dlls/kernelbase/process.c](https://github.com/wine-mirror/wine/blob/wine-11.0/dlls/kernelbase/process.c) | `3656e40280d80d86a5684df45eb4e4ddf78df6d4` | 1877 |
| [wine-mirror/wine · wine-11.0 · dlls/combase/combase.spec](https://github.com/wine-mirror/wine/blob/wine-11.0/dlls/combase/combase.spec) | `9018b0138230a9583103f6d7cda8ad2f77323fc2` | 356 |
| [wine-mirror/wine · wine-11.0 · dlls/combase/tests/roapi.c](https://github.com/wine-mirror/wine/blob/wine-11.0/dlls/combase/tests/roapi.c) | `e4100cb11bc8a06ab36cbc1e8d2350f371c566cf` | 658 |
| [wine-mirror/wine · wine-11.0 · dlls/ole32/tests/compobj.c](https://github.com/wine-mirror/wine/blob/wine-11.0/dlls/ole32/tests/compobj.c) | `2c4cc566f3aa815fa31659ad52877138471b84d9` | 4530 |
| [wine-mirror/wine · wine-11.0 · dlls/rpcrt4/tests/rpc.c](https://github.com/wine-mirror/wine/blob/wine-11.0/dlls/rpcrt4/tests/rpc.c) | `c2f6b945d9766be1cd0dcf4434410e4e48eaa208` | 1279 |
| [wine-mirror/wine · wine-11.0 · dlls/mscoree/tests/mscoree.c](https://github.com/wine-mirror/wine/blob/wine-11.0/dlls/mscoree/tests/mscoree.c) | `24ba698b3ff866a8a12872141b91fe85ed2cf517` | 926 |
| [wine-mirror/wine · wine-11.0 · dlls/wbemprox/tests/query.c](https://github.com/wine-mirror/wine/blob/wine-11.0/dlls/wbemprox/tests/query.c) | `5be4ade6dce2c6e7ac93faf83ccf42dabb8c564d` | 2653 |
| [wine-mirror/wine · wine-11.0 · dlls/msi/tests/install.c](https://github.com/wine-mirror/wine/blob/wine-11.0/dlls/msi/tests/install.c) | `dc1dd24fe58d6a41061a6e7d37db11c63f14628e` | 6454 |
| [wine-mirror/wine · wine-11.0 · dlls/windows.applicationmodel/package.c](https://github.com/wine-mirror/wine/blob/wine-11.0/dlls/windows.applicationmodel/package.c) | `5d5518848ed7b1829d0a23050d5daa2f3cf520d5` | 537 |
| [wine-mirror/wine · wine-11.0 · dlls/windows.applicationmodel/windows.applicationmodel.spec](https://github.com/wine-mirror/wine/blob/wine-11.0/dlls/windows.applicationmodel/windows.applicationmodel.spec) | `20a8bfa98eaeb6b113de5b794cb9ac9228be4d32` | 4 |
| [wine-mirror/wine · wine-11.0 · dlls/mshtml/mshtml.spec](https://github.com/wine-mirror/wine/blob/wine-11.0/dlls/mshtml/mshtml.spec) | `8fd737a02f423b8da0b5591b9ad0903c624b1297` | 18 |
| [wine-mirror/wine · wine-11.0 · dlls/odbc32/proxyodbc.c](https://github.com/wine-mirror/wine/blob/wine-11.0/dlls/odbc32/proxyodbc.c) | `dbe080f424f7d55db5b22263a46bcdc9374b467d` | 8255 |
| [wine-mirror/wine · wine-11.0 · dlls/msado15/connection.c](https://github.com/wine-mirror/wine/blob/wine-11.0/dlls/msado15/connection.c) | `02bd35c6e955a19bc2b66f453285d1a1fbf3730d` | 1008 |
| [wine-mirror/wine · wine-11.0 · dlls/msado15/recordset.c](https://github.com/wine-mirror/wine/blob/wine-11.0/dlls/msado15/recordset.c) | `d0e2a32d835291e0a4e316ce838137470db0c6a7` | 3727 |
| [wine-mirror/wine · wine-11.0 · dlls/msdaps/msdaps.spec](https://github.com/wine-mirror/wine/blob/wine-11.0/dlls/msdaps/msdaps.spec) | `b16365d0c9fc216f15ba2cbb479440656177b77e` | 5 |
| [wine-mono/wine-mono · branche par défaut · README.md](https://github.com/wine-mono/wine-mono/blob/main/README.md) | `33866c916ec1ac511e8ae453e9ea0be7347c5ca2` | 108 |
| [microsoft/msix-packaging · master · README.md](https://github.com/microsoft/msix-packaging/blob/master/README.md) | `531be30102c0d43f01f95b673c44a280f165f408` | 210 |
| [dotnet/wpf · branche par défaut · README.md](https://github.com/dotnet/wpf/blob/main/README.md) | `2075d8550b08b344f9ade429ce1df70a0494a857` | 84 |
| [dotnet/winforms · branche par défaut · README.md](https://github.com/dotnet/winforms/blob/main/README.md) | `e55dc9e2d3e85a95ed8e0d09e6108c1bc47d62bf` | 99 |
| [dotnet/runtime · branche par défaut · README.md](https://github.com/dotnet/runtime/blob/main/README.md) | `286ef22a1813b5e4aa368e3f504ee5cf09942b13` | 74 |
| [wine-mirror/wine · wine-11.0 · dlls/kernelbase/version.c](https://github.com/wine-mirror/wine/blob/wine-11.0/dlls/kernelbase/version.c) | `d3399bc29aad4c0174646b5d01172acbe4dc258c` | 1768 |
| [wine-mirror/wine · wine-11.18 · dlls/kernelbase/version.c](https://github.com/wine-mirror/wine/blob/wine-11.18/dlls/kernelbase/version.c) | `809577afcfc8154040a41825304d7775541e86f0` | 1858 |
| [wine-mirror/wine · wine-11.0 · dlls/kernelbase/loader.c](https://github.com/wine-mirror/wine/blob/wine-11.0/dlls/kernelbase/loader.c) | `f6347c1cc9ce993b92897c25247041e678b4c289` | 1271 |
| [wine-mirror/wine · wine-11.18 · dlls/kernelbase/loader.c](https://github.com/wine-mirror/wine/blob/wine-11.18/dlls/kernelbase/loader.c) | `6c6f1f31881b3d78c20244e4839f0e944cf8e890` | 1281 |
| [wine-mirror/wine · wine-11.18 · dlls/windows.applicationmodel/package.c](https://github.com/wine-mirror/wine/blob/wine-11.18/dlls/windows.applicationmodel/package.c) | `5d5518848ed7b1829d0a23050d5daa2f3cf520d5` | 537 |
| [wine-mirror/wine · wine-11.18 · dlls/combase/combase.spec](https://github.com/wine-mirror/wine/blob/wine-11.18/dlls/combase/combase.spec) | `19249e17f8707d024264caca5c840b83f4d5ee16` | 356 |
| [wine-mirror/wine · wine-11.0 · dlls/ole32/ole32.spec](https://github.com/wine-mirror/wine/blob/wine-11.0/dlls/ole32/ole32.spec) | `c600bc3d97df0aac67743e3fbd7afd870a1be399` | 303 |
| [wine-mirror/wine · wine-11.0 · dlls/rpcrt4/rpcrt4.spec](https://github.com/wine-mirror/wine/blob/wine-11.0/dlls/rpcrt4/rpcrt4.spec) | `428bf0a81ed18b3c33af6afebdd4a2f0528f80a6` | 534 |
| [wine-mirror/wine · wine-11.0 · dlls/mscoree/mscoree.spec](https://github.com/wine-mirror/wine/blob/wine-11.0/dlls/mscoree/mscoree.spec) | `92e0f60b718e21624c9e5377e381aca2ba72ec90` | 120 |
| [wine-mirror/wine · wine-11.0 · dlls/msi/msi.spec](https://github.com/wine-mirror/wine/blob/wine-11.0/dlls/msi/msi.spec) | `406a9104629c91e39a55ded15d5f92e82e852335` | 299 |
| [wine-mirror/wine · wine-11.0 · dlls/oleaut32/oleaut32.spec](https://github.com/wine-mirror/wine/blob/wine-11.0/dlls/oleaut32/oleaut32.spec) | `21b52f1f06e171ce410ab8ec01ab98c0fe409f7c` | 420 |
| [wine-mirror/wine · wine-11.0 · dlls/wbemprox/wbemprox.spec](https://github.com/wine-mirror/wine/blob/wine-11.0/dlls/wbemprox/wbemprox.spec) | `b16365d0c9fc216f15ba2cbb479440656177b77e` | 5 |
| [wine-mirror/wine · wine-11.18 · dlls/combase/combase.c](https://github.com/wine-mirror/wine/blob/wine-11.18/dlls/combase/combase.c) | `94e256f7cc1771a6a29e2f3e6399e05ebbdf5511` | 3641 |
| [wine-mirror/wine · wine-11.18 · dlls/combase/roapi.c](https://github.com/wine-mirror/wine/blob/wine-11.18/dlls/combase/roapi.c) | `6085b4897a1593b6c42794182c9ce551a3d5c947` | 641 |
| [Winetricks/winetricks · branche par défaut · README.md](https://github.com/Winetricks/winetricks/blob/master/README.md) | `91adb6f542e15605f122ae720bb415241978fbe9` | 236 |
| [microsoft/msix-packaging · master · MsixCore/README.md](https://github.com/microsoft/msix-packaging/blob/master/MsixCore/README.md) | `acb474e51fbd1af2024dbb307475c0e6f6d62d45` | 82 |
| [microsoft/msix-packaging · master · LICENSE](https://github.com/microsoft/msix-packaging/blob/master/LICENSE) | `3ed65532b8576a1bee0e39f284f35337cd7fc717` | 22 |
| [wine-mirror/wine · wine-11.0 · dlls/odbc32/unixlib.c](https://github.com/wine-mirror/wine/blob/wine-11.0/dlls/odbc32/unixlib.c) | `daaec02209459fa37479c0d7f2776be8b459f96e` | 3816 |
| [wine-mirror/wine · wine-11.18 · dlls/msado15/connection.c](https://github.com/wine-mirror/wine/blob/wine-11.18/dlls/msado15/connection.c) | `bba1a8fd8b94cfe574b5c8411fe907e123e95a37` | 1086 |

### Chemins Wine 11.0 non récupérés
- `dlls/kernelbase/appmodel.c` — non récupéré, 404 ; aucune conclusion d'absence globale.
- `dlls/appxpackaging/appxpackaging.spec` — non récupéré, 404 ; aucune conclusion d'absence globale.
- `dlls/windows.management.deployment/windows.management.deployment.spec` — non récupéré, 404 ; aucune conclusion d'absence globale.
- `dlls/windows.management.deployment/main.c` — non récupéré, 404 ; aucune conclusion d'absence globale.
- `dlls/appmodel/appmodel.spec` — non récupéré, 404 ; aucune conclusion d'absence globale.


