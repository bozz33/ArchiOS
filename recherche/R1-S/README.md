# R1-S — premier banc différentiel Win32

**Statut au 28 décembre 2026 :** première campagne réelle en VM terminée sur [le run 52287835583](evidence/2026-12-28-run-52287835583/README.md), 252/252 comparaisons réussies sur Windows Server 2025 et Wine 9.0. Le comparateur a aussi été testé sur fixtures. Aucun résultat Windows/Wine réel ne doit être déduit des fixtures. Sur décision de l'utilisateur, **les VM sont autorisées pour le laboratoire**, mais Windows invité et VM requise restent exclus de l'architecture de production d'ArchiOS. Les essais physiques ultérieurs restent nécessaires pour GPU, pilotes, UEFI/Secure Boot et performances matérielles.

## 1. Recette et périmètre

Le programme original [win32_sync_probe.c](win32_sync_probe.c) émet du JSONL versionné, métadonnées (taille pointeur, détection du runtime par export Wine), valeurs attendues/observées, GetLastError sur les appels défaillants, métriques de durée à part, résumé final. [suite_spec.json](suite_spec.json) fixe les 84 assertions de 11 familles. Les tests S01–S11 correspondent à R0.3. S12 est un test d'environnement distinct. Un échec de création ou de thread peut empêcher des cas suivants; le comparateur traite l'absence comme MISSING et refuse de conclure succès. Attentes bornées et timeout externe 60 s; pas de test du comportement indéfini (fermeture d'un handle en pleine attente). Le code initial R0 reste archivé sans réécriture.

| Famille | Contrat ciblé |
|---|---|
| S01 | événement manuel persistant et reset |
| S02 | événement automatique consommé |
| S03 | sémaphore et erreur de dépassement |
| S04 | mutex récursif et erreur non-propriétaire |
| S05 | mutex abandonné après sortie de thread et propriété réattribuée |
| S06 | WaitAny, index le plus bas |
| S07 | WaitAll ne consomme pas partiellement avant satisfaction |
| S08 | timers relatif et absolu, retour fonctionnel; temps diagnostiques sans seuil de performance |
| S09 | interruption APC en attente alertable |
| S10 | 4 threads × 256 incréments protégés, jointure, retours et fermeture des handles créés par le test |
| S11 | copie avec SYNCHRONIZE seul, modification refusée, attente autorisée |
| S12 | comparaison Wine avec chemin NTSYNC prouvé et Wine sans chemin NTSYNC, même binaire; **non exécuté** |

S10 n'est pas un test exhaustif de fuite de ressources ni d'endurance. S08 n'établit pas la précision temporelle tant que les seuils ne sont pas calibrés. La sonde ne mesure pas la compatibilité de toutes les API Win32.

## 2. Exécution via GitHub Actions

Le [workflow](../../.github/workflows/recherche-r1.yml) compile une fois PE x64 avec MinGW-w64 dans une VM Linux hébergée; archive le binaire, le binaire historique R0 (compilé à titre de contrôle de build), SHA-256 et le compilateur. Les jobs Windows et Linux/Wine téléchargent le même artifact, vérifient le digest et exécutent **le binaire R1-S** trois fois. Les jobs publient stdout/stderr et rapport JSON; le comparateur refuse les binaires différents, cas absents des deux côtés, échecs égaux, valeurs attendues incohérentes, JSON dupliqué/non fini, répétitions en nombre différent. Les métriques ne sont pas comparées comme valeurs fonctionnelles. Les erreurs ou timeouts ne peuvent pas être comptés PASS.

Version Wine : paquet de la distribution Ubuntu 24.04 du runner. Ne pas supposer Wine 11.x; lire la version effectivement enregistrée. Le workflow est une première campagne de **smoke différentiel en VM** avec une distribution non ArchiOS et un runtime non nécessairement retenu. Il ne qualifie pas la production, le backend NTSYNC ni le GPU. Actions épinglées sur SHA, permissions lecture seule, délais bornés, artefacts retenus 7 jours. La règle de promotion n'est pas automatique. Les traces éventuellement générées peuvent contenir des chemins locaux; examiner/expurger toute preuve avant publication durable. Les labels standard de runner GitHub sont des VM; voir [documentation GitHub](https://docs.github.com/en/actions/reference/runners/github-hosted-runners).

## 3. Reproduction sur VM dédiées

Ne jamais utiliser un Wineprefix de travail, de vrais documents ou des secrets. Préparer deux VM de laboratoire x86-64 : Windows légal et Linux avec Wine, paquets signés, même binaire téléchargé via le run de build vérifié. Un snapshot VM est utile pour les essais de laboratoire, pas une composante d'ArchiOS. Les ISO et licences Windows ne sont pas fournies dans le dépôt. Ne pas installer de VM/ISO à distance sans autorisation spécifique.

Compilation une seule fois sur Linux avec MinGW-w64 déjà installé :

```sh
x86_64-w64-mingw32-gcc -std=c11 -Wall -Wextra -Werror -O2 -static win32_sync_probe.c -o win32_sync_probe.exe
sha256sum win32_sync_probe.exe > SHA256SUMS
x86_64-w64-mingw32-gcc --version
```

Conserver le hash du build dans un manifeste authentifié, vérifier l'intégrité du transfert. Dans la VM Windows (PowerShell, Python 3.12+), copier exactement le PE et le kit puis :

```powershell
$sha = ((Get-Content SHA256SUMS | Select-String 'win32_sync_probe.exe$').Line -split '\s+')[0]
python qualification.py run --mode windows --scope lab_vm --exe win32_sync_probe.exe --sha256 $sha --repeat 3 --out windows-evidence
```

Dans une VM Linux avec Wine installé et neuf, utiliser un préfixe isolé :

```sh
export WINEPREFIX="$(mktemp -d)"
wineboot -u
sha=$(awk '$2 == "win32_sync_probe.exe" {print $1}' SHA256SUMS)
python3 qualification.py run --mode wine --scope lab_vm --exe win32_sync_probe.exe --sha256 "$sha" --repeat 3 --out wine-evidence
python3 qualification.py compare --windows windows-evidence/report.json --wine wine-evidence/report.json --out compare.json
```

Récupérer les deux répertoires et la preuve build. Pour une campagne Wine 11.x, installer une version de distribution ou WineHQ dont la source/signature sont vérifiées, geler version et dépendances. Pour S12, prévoir deux VM Linux identiques ou deux snapshots/configurations avec noyaux documentés, Wine identique, mode NTSYNC réellement contrôlé; vérifier config/driver et trace d'utilisation des ioctl/correspondance au source Wine. **La présence de /dev/ntsync ne suffit pas pour prouver le chemin**. Les traces exactes d'activation/repli devront être collectées et expurgées, en fonction de l'implémentation de Wine choisie. Aucune modification de la sécurité de l'hôte pour activer un chemin; pas de faux indicateur backend. La qualification physique est distincte.

## 4. Protocole de preuve et validation locale

- Comparateur : 19 tests synthétiques exécutés localement, [journal](validation_locale.txt).
- L'hôte initial ne dispose pas de MinGW-w64, Wine, KVM ni d'un accès direct à une VM Windows. La CI a réussi la compilation et les exécutions VM; voir [preuves vérifiées](evidence/2026-12-28-run-52287835583/README.md). Un résultat VM documenté sera une preuve d'exécution fonctionnelle ciblée, distincte de la validation physique.
- Le comparateur exige trois répétitions pour le protocole nominal (le CLI autorise une ou deux répétitions pour diagnostic); un succès n'est pas une preuve de sécurité, de performance, de support PE32, de toutes les interfaces ou de matériel physique.
- Le fichier report JSON est une collecte de laboratoire, non un format d'attestation cryptographique. Vérifier les preuves brutes, SHA, environnement, logs et provenance. Les fixtures ne peuvent pas être promues en résultats réels.
- Pour réexécuter les tests uniquement : `python3 -m unittest discover -s tests -v`.

Références API : [WaitForSingleObject](https://learn.microsoft.com/en-us/windows/win32/api/synchapi/nf-synchapi-waitforsingleobject), [WaitForMultipleObjects](https://learn.microsoft.com/en-us/windows/win32/api/synchapi/nf-synchapi-waitformultipleobjects), [WaitForSingleObjectEx](https://learn.microsoft.com/en-us/windows/win32/api/synchapi/nf-synchapi-waitforsingleobjectex), [APC](https://learn.microsoft.com/en-us/windows/win32/sync/asynchronous-procedure-calls), [NTSYNC](https://docs.kernel.org/userspace-api/ntsync.html).
