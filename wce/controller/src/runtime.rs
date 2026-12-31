//! Gestion du magasin de runtimes : import local vérifié par empreintes,
//! sélection versionnée, contrôle d'intégrité et suppression.

use crate::error::{Error, Result};
use crate::ids::valid_id;
use crate::json::Json;
use crate::lock::LockMode;
use crate::manifest::{
    load_manifest, resolve_link_target, EntryKind, Qualification, RuntimeKind, RuntimeSpec,
};
use crate::sha256::sha256_file;
use crate::store::{RuntimeRecord, Store};
use crate::util::{atomic_write, now_unix, sync_dir, unique_nonce};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Component, Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportOutcome {
    pub id: String,
    pub kind: RuntimeKind,
    pub files: usize,
    pub symlinks: usize,
    pub bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerifyReport {
    pub id: String,
    pub files: usize,
    pub symlinks: usize,
    pub bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeSummary {
    pub id: String,
    pub kind: RuntimeKind,
    pub version: String,
    pub qualification: Qualification,
    pub selected_for: Option<RuntimeKind>,
    pub license: String,
    pub source: String,
}

impl RuntimeSummary {
    pub fn to_json(&self) -> Json {
        Json::obj([
            ("id", Json::Str(self.id.clone())),
            ("kind", Json::Str(self.kind.as_str().to_string())),
            ("version", Json::Str(self.version.clone())),
            (
                "qualification",
                Json::Str(self.qualification.as_str().to_string()),
            ),
            (
                "selected_for",
                self.selected_for
                    .map_or(Json::Null, |kind| Json::Str(kind.as_str().to_string())),
            ),
            ("license", Json::Str(self.license.clone())),
            ("source", Json::Str(self.source.clone())),
        ])
    }
}

struct StagingGuard {
    path: Option<PathBuf>,
}

impl Drop for StagingGuard {
    fn drop(&mut self) {
        if let Some(path) = self.path.take() {
            let _ = fs::remove_dir_all(path);
        }
    }
}

fn join_relative(root: &Path, relative: &str) -> PathBuf {
    let mut path = root.to_path_buf();
    for segment in relative.split('/') {
        path.push(segment);
    }
    path
}

fn resolve_source_file(root: &Path, relative: &str) -> Result<PathBuf> {
    let mut current = root.to_path_buf();
    for segment in relative.split('/') {
        current.push(segment);
        let metadata = fs::symlink_metadata(&current)
            .map_err(|error| Error::io(format!("source '{}' inaccessible", relative), error))?;
        if metadata.file_type().is_symlink() {
            return Err(Error::new(format!(
                "source '{}' : lien symbolique refusé",
                relative
            )));
        }
    }
    let metadata = fs::symlink_metadata(&current)
        .map_err(|error| Error::io(format!("source '{}' inaccessible", relative), error))?;
    if !metadata.file_type().is_file() {
        return Err(Error::new(format!(
            "source '{}' : fichier ordinaire attendu",
            relative
        )));
    }
    let canonical = fs::canonicalize(&current)
        .map_err(|error| Error::io(format!("résolution de '{}'", relative), error))?;
    if canonical == root || !canonical.starts_with(root) {
        return Err(Error::new(format!(
            "source '{}' : chemin hors de la racine autorisée",
            relative
        )));
    }
    Ok(canonical)
}

pub fn import(
    store: &Store,
    manifest_path: &Path,
    id: Option<&str>,
    files_root: Option<&Path>,
) -> Result<ImportOutcome> {
    store.require_initialized()?;
    let manifest = load_manifest(manifest_path)?;
    let spec: RuntimeSpec = match id {
        Some(requested) => manifest
            .runtimes
            .iter()
            .find(|runtime| runtime.id == requested)
            .cloned()
            .ok_or_else(|| {
                Error::new(format!(
                    "runtime '{requested}' absent du manifeste {}",
                    manifest_path.display()
                ))
            })?,
        None => {
            if manifest.runtimes.len() == 1 {
                manifest.runtimes[0].clone()
            } else if manifest.runtimes.is_empty() {
                return Err(Error::new(format!(
                    "manifeste {} : aucun runtime déclaré",
                    manifest_path.display()
                )));
            } else {
                return Err(Error::new(
                    "plusieurs runtimes dans le manifeste : préciser --id",
                ));
            }
        }
    };

    let _state_lock = store.lock_state(LockMode::Shared)?;
    let _runtime_lock = store.lock_runtime(&spec.id, LockMode::Exclusive)?;
    let final_dir = store.runtime_dir(&spec.id);
    match fs::symlink_metadata(&final_dir) {
        Ok(_) => {
            return Err(Error::new(format!(
                "runtime '{}' déjà installé dans {}",
                spec.id,
                final_dir.display()
            )))
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => {
            return Err(Error::io(
                format!("inspection de {}", final_dir.display()),
                error,
            ))
        }
    }

    let default_root = manifest_path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let root = files_root.unwrap_or(default_root);
    let canonical_root = fs::canonicalize(root)
        .map_err(|error| Error::io(format!("racine des fichiers {}", root.display()), error))?;
    let root_metadata = fs::metadata(&canonical_root)
        .map_err(|error| Error::io(format!("inspection de {}", canonical_root.display()), error))?;
    if !root_metadata.is_dir() {
        return Err(Error::new(format!(
            "racine des fichiers {} : répertoire attendu",
            canonical_root.display()
        )));
    }

    let staging_path = store.runtimes_dir().join(format!(
        ".staging-{}-{}-{}",
        spec.id,
        std::process::id(),
        unique_nonce()
    ));
    fs::create_dir(&staging_path).map_err(|error| {
        Error::io(
            format!("création du staging {}", staging_path.display()),
            error,
        )
    })?;
    let mut guard = StagingGuard {
        path: Some(staging_path.clone()),
    };
    let tree = staging_path.join("tree");
    fs::create_dir(&tree)
        .map_err(|error| Error::io(format!("création de {}", tree.display()), error))?;

    let mut total_bytes = 0u64;
    let mut file_count = 0usize;
    #[cfg(unix)]
    let mut symlink_count = 0usize;
    #[cfg(not(unix))]
    let symlink_count = 0usize;
    for file in spec
        .files
        .iter()
        .filter(|file| file.kind == EntryKind::File)
    {
        let expected_sha = file.sha256.as_deref().ok_or_else(|| {
            Error::new(format!(
                "runtime '{}' : empreinte absente pour '{}'",
                spec.id, file.path
            ))
        })?;
        let source = resolve_source_file(&canonical_root, &file.path)?;
        let source_metadata = fs::metadata(&source)
            .map_err(|error| Error::io(format!("inspection de '{}'", file.path), error))?;
        if let Some(expected) = file.size {
            if source_metadata.len() != expected {
                return Err(Error::new(format!(
                    "source '{}' : taille {} différente de la taille déclarée {}",
                    file.path,
                    source_metadata.len(),
                    expected
                )));
            }
        }
        let destination = join_relative(&tree, &file.path);
        if let Some(parent) = destination.parent() {
            fs::create_dir_all(parent).map_err(|error| {
                Error::io(
                    format!("création du répertoire {}", parent.display()),
                    error,
                )
            })?;
        }
        fs::copy(&source, &destination).map_err(|error| {
            Error::io(
                format!("copie de '{}' vers {}", file.path, destination.display()),
                error,
            )
        })?;
        #[cfg(unix)]
        if let Some(mode) = file.mode {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&destination, fs::Permissions::from_mode(mode)).map_err(
                |error| Error::io(format!("application du mode de '{}'", file.path), error),
            )?;
        }
        let copied_metadata = fs::metadata(&destination)
            .map_err(|error| Error::io(format!("inspection de '{}'", file.path), error))?;
        if let Some(expected) = file.size {
            if copied_metadata.len() != expected {
                return Err(Error::new(format!(
                    "copie '{}' : taille {} différente de {}",
                    file.path,
                    copied_metadata.len(),
                    expected
                )));
            }
        }
        let digest = sha256_file(&destination)
            .map_err(|error| Error::io(format!("empreinte de la copie '{}'", file.path), error))?;
        if digest != expected_sha {
            return Err(Error::new(format!(
                "source '{}' : empreinte SHA-256 divergente (attendu {}, obtenu {})",
                file.path, expected_sha, digest
            )));
        }
        // Windows exige un accès en écriture pour FlushFileBuffers (sync_all).
        let handle = fs::OpenOptions::new()
            .write(true)
            .open(&destination)
            .map_err(|error| Error::io(format!("ouverture de '{}'", file.path), error))?;
        handle
            .sync_all()
            .map_err(|error| Error::io(format!("synchronisation de '{}'", file.path), error))?;
        total_bytes += copied_metadata.len();
        file_count += 1;
    }

    #[cfg(unix)]
    {
        let canonical_tree = fs::canonicalize(&tree)
            .map_err(|error| Error::io(format!("résolution de {}", tree.display()), error))?;
        for file in spec
            .files
            .iter()
            .filter(|file| file.kind == EntryKind::Symlink)
        {
            let target = file.target.as_deref().ok_or_else(|| {
                Error::new(format!(
                    "runtime '{}' : cible absente pour le lien '{}'",
                    spec.id, file.path
                ))
            })?;
            let destination = join_relative(&tree, &file.path);
            if let Some(parent) = destination.parent() {
                fs::create_dir_all(parent).map_err(|error| {
                    Error::io(
                        format!("création du répertoire {}", parent.display()),
                        error,
                    )
                })?;
            }
            std::os::unix::fs::symlink(target, &destination)
                .map_err(|error| Error::io(format!("création du lien '{}'", file.path), error))?;
            let resolved_relative = resolve_link_target(&file.path, target)?;
            let resolved_path = join_relative(&tree, &resolved_relative);
            fs::metadata(&resolved_path).map_err(|error| {
                Error::io(format!("cible du lien '{}' invalide", file.path), error)
            })?;
            let canonical_target = fs::canonicalize(&resolved_path).map_err(|error| {
                Error::io(
                    format!("résolution de la cible du lien '{}'", file.path),
                    error,
                )
            })?;
            if !canonical_target.starts_with(&canonical_tree) {
                return Err(Error::new(format!(
                    "lien symbolique '{}' : cible hors du runtime",
                    file.path
                )));
            }
            symlink_count += 1;
        }
    }
    #[cfg(not(unix))]
    {
        if spec
            .files
            .iter()
            .any(|file| file.kind == EntryKind::Symlink)
        {
            return Err(Error::new(
                "runtime avec liens symboliques : import non pris en charge sur cet hôte",
            ));
        }
    }

    let record = RuntimeRecord {
        spec: spec.clone(),
        installed_unix: now_unix(),
    };
    let mut text = record.to_json().to_string_pretty();
    text.push('\n');
    atomic_write(&staging_path.join("runtime.json"), text.as_bytes())?;
    fs::rename(&staging_path, &final_dir).map_err(|error| {
        Error::io(
            format!(
                "installation atomique de {} vers {}",
                staging_path.display(),
                final_dir.display()
            ),
            error,
        )
    })?;
    guard.path = None;
    sync_dir(&store.runtimes_dir());
    Ok(ImportOutcome {
        id: spec.id,
        kind: spec.kind,
        files: file_count,
        symlinks: symlink_count,
        bytes: total_bytes,
    })
}

fn relative_path(root: &Path, path: &Path) -> Result<String> {
    let relative = path
        .strip_prefix(root)
        .map_err(|_| Error::new(format!("chemin hors du runtime : {}", path.display())))?;
    let mut segments = Vec::new();
    for component in relative.components() {
        match component {
            Component::Normal(segment) => {
                let segment = segment.to_str().ok_or_else(|| {
                    Error::new(format!(
                        "nom de fichier non UTF-8 dans le runtime : {}",
                        path.display()
                    ))
                })?;
                segments.push(segment.to_string());
            }
            _ => {
                return Err(Error::new(format!(
                    "composante de chemin inattendue : {}",
                    path.display()
                )))
            }
        }
    }
    Ok(segments.join("/"))
}

fn collect_tree(
    root: &Path,
    current: &Path,
    files: &mut BTreeMap<String, PathBuf>,
    symlinks: &mut BTreeMap<String, PathBuf>,
) -> Result<()> {
    let mut entries = Vec::new();
    let directory = fs::read_dir(current)
        .map_err(|error| Error::io(format!("lecture de {}", current.display()), error))?;
    for entry in directory {
        entries.push(entry.map_err(|error| Error::io("parcours du runtime", error))?);
    }
    entries.sort_by_key(|entry| entry.file_name());
    for entry in entries {
        let path = entry.path();
        let metadata = fs::symlink_metadata(&path)
            .map_err(|error| Error::io(format!("inspection de {}", path.display()), error))?;
        let file_type = metadata.file_type();
        if file_type.is_symlink() {
            let relative = relative_path(root, &path)?;
            symlinks.insert(relative, path);
        } else if file_type.is_dir() {
            collect_tree(root, &path, files, symlinks)?;
        } else if file_type.is_file() {
            let relative = relative_path(root, &path)?;
            files.insert(relative, path);
        } else {
            return Err(Error::new(format!(
                "type de fichier non pris en charge dans le runtime : {}",
                path.display()
            )));
        }
    }
    Ok(())
}

pub fn verify(store: &Store, id: &str) -> Result<VerifyReport> {
    store.require_initialized()?;
    if !valid_id(id) {
        return Err(Error::new(format!(
            "identifiant de runtime invalide '{id}'"
        )));
    }
    let _runtime_lock = store.lock_runtime(id, LockMode::Shared)?;
    verify_locked(store, id)
}

/// Variante de `verify` pour les appelants qui détiennent déjà le verrou
/// partagé du runtime (évite un second verrou sur le même fichier).
pub(crate) fn verify_locked(store: &Store, id: &str) -> Result<VerifyReport> {
    let record = store
        .load_runtime(id)?
        .ok_or_else(|| Error::new(format!("runtime '{id}' non installé")))?;
    let tree = store.runtime_tree_dir(id);
    let tree_metadata = fs::symlink_metadata(&tree)
        .map_err(|error| Error::io(format!("inspection de {}", tree.display()), error))?;
    if tree_metadata.file_type().is_symlink() || !tree_metadata.file_type().is_dir() {
        return Err(Error::new(format!(
            "runtime '{id}' : arborescence {} invalide",
            tree.display()
        )));
    }
    let mut actual_files = BTreeMap::new();
    let mut actual_symlinks = BTreeMap::new();
    collect_tree(&tree, &tree, &mut actual_files, &mut actual_symlinks)?;
    let expected_files: BTreeSet<&str> = record
        .spec
        .files
        .iter()
        .filter(|file| file.kind == EntryKind::File)
        .map(|file| file.path.as_str())
        .collect();
    let expected_symlinks: BTreeSet<&str> = record
        .spec
        .files
        .iter()
        .filter(|file| file.kind == EntryKind::Symlink)
        .map(|file| file.path.as_str())
        .collect();
    let mut verified_bytes = 0u64;
    let mut verified_files = 0usize;
    for file in record
        .spec
        .files
        .iter()
        .filter(|file| file.kind == EntryKind::File)
    {
        let path = actual_files.get(&file.path).ok_or_else(|| {
            Error::new(format!("runtime '{id}' : fichier manquant '{}'", file.path))
        })?;
        let expected_sha = file.sha256.as_deref().ok_or_else(|| {
            Error::new(format!(
                "runtime '{id}' : empreinte absente pour '{}'",
                file.path
            ))
        })?;
        let metadata = fs::symlink_metadata(path)
            .map_err(|error| Error::io(format!("inspection de '{}'", file.path), error))?;
        if let Some(size) = file.size {
            if metadata.len() != size {
                return Err(Error::new(format!(
                    "runtime '{id}' : taille de '{}' divergente ({} au lieu de {})",
                    file.path,
                    metadata.len(),
                    size
                )));
            }
        }
        #[cfg(unix)]
        if let Some(mode) = file.mode {
            use std::os::unix::fs::PermissionsExt;
            if metadata.permissions().mode() & 0o777 != mode & 0o777 {
                return Err(Error::new(format!(
                    "runtime '{id}' : mode de '{}' divergent",
                    file.path
                )));
            }
        }
        let digest = sha256_file(path)
            .map_err(|error| Error::io(format!("empreinte de '{}'", file.path), error))?;
        if digest != expected_sha {
            return Err(Error::new(format!(
                "runtime '{id}' : empreinte de '{}' divergente",
                file.path
            )));
        }
        verified_bytes += metadata.len();
        verified_files += 1;
    }
    let canonical_tree = fs::canonicalize(&tree)
        .map_err(|error| Error::io(format!("résolution de {}", tree.display()), error))?;
    let mut verified_symlinks = 0usize;
    for file in record
        .spec
        .files
        .iter()
        .filter(|file| file.kind == EntryKind::Symlink)
    {
        let path = actual_symlinks.get(&file.path).ok_or_else(|| {
            Error::new(format!(
                "runtime '{id}' : lien symbolique manquant '{}'",
                file.path
            ))
        })?;
        let target = fs::read_link(path)
            .map_err(|error| Error::io(format!("lecture du lien '{}'", file.path), error))?;
        let target = target.to_str().ok_or_else(|| {
            Error::new(format!(
                "runtime '{id}' : cible de lien non UTF-8 '{}'",
                file.path
            ))
        })?;
        if Some(target) != file.target.as_deref() {
            return Err(Error::new(format!(
                "runtime '{id}' : cible du lien '{}' divergente",
                file.path
            )));
        }
        let resolved_relative = resolve_link_target(&file.path, target)?;
        let resolved_path = join_relative(&tree, &resolved_relative);
        let metadata = fs::metadata(&resolved_path)
            .map_err(|error| Error::io(format!("cible du lien '{}' invalide", file.path), error))?;
        if !metadata.is_file() && !metadata.is_dir() {
            return Err(Error::new(format!(
                "runtime '{id}' : cible du lien '{}' invalide",
                file.path
            )));
        }
        let canonical_target = fs::canonicalize(&resolved_path).map_err(|error| {
            Error::io(
                format!("résolution de la cible du lien '{}'", file.path),
                error,
            )
        })?;
        if !canonical_target.starts_with(&canonical_tree) {
            return Err(Error::new(format!(
                "runtime '{id}' : cible du lien '{}' hors du runtime",
                file.path
            )));
        }
        verified_symlinks += 1;
    }
    for extra in actual_files.keys() {
        if !expected_files.contains(extra.as_str()) {
            return Err(Error::new(format!(
                "runtime '{id}' : fichier inattendu '{}'",
                extra
            )));
        }
    }
    for extra in actual_symlinks.keys() {
        if !expected_symlinks.contains(extra.as_str()) {
            return Err(Error::new(format!(
                "runtime '{id}' : lien symbolique inattendu '{}'",
                extra
            )));
        }
    }
    if record.spec.kind == RuntimeKind::Wine {
        let _ = entrypoint_path(store, &record)?;
    }
    Ok(VerifyReport {
        id: id.to_string(),
        files: verified_files,
        symlinks: verified_symlinks,
        bytes: verified_bytes,
    })
}

pub fn entrypoint_path(store: &Store, record: &RuntimeRecord) -> Result<PathBuf> {
    let entrypoint = record.spec.entrypoint.as_ref().ok_or_else(|| {
        Error::new(format!(
            "runtime '{}' : aucun entrypoint déclaré",
            record.spec.id
        ))
    })?;
    let tree = store.runtime_tree_dir(&record.spec.id);
    let tree_metadata = fs::symlink_metadata(&tree).map_err(|error| {
        Error::io(
            format!(
                "runtime '{}' : arborescence {} inaccessible",
                record.spec.id,
                tree.display()
            ),
            error,
        )
    })?;
    if tree_metadata.file_type().is_symlink() || !tree_metadata.file_type().is_dir() {
        return Err(Error::new(format!(
            "runtime '{}' : arborescence invalide",
            record.spec.id
        )));
    }
    let mut path = tree;
    for segment in entrypoint.split('/') {
        path.push(segment);
        let metadata = fs::symlink_metadata(&path).map_err(|error| {
            Error::io(
                format!(
                    "runtime '{}' : entrypoint '{}' inaccessible",
                    record.spec.id, entrypoint
                ),
                error,
            )
        })?;
        if metadata.file_type().is_symlink() {
            return Err(Error::new(format!(
                "runtime '{}' : lien symbolique refusé pour l'entrypoint",
                record.spec.id
            )));
        }
    }
    let metadata = fs::symlink_metadata(&path).map_err(|error| {
        Error::io(
            format!("runtime '{}' : entrypoint inaccessible", record.spec.id),
            error,
        )
    })?;
    if !metadata.file_type().is_file() {
        return Err(Error::new(format!(
            "runtime '{}' : entrypoint '{}' n'est pas un fichier ordinaire",
            record.spec.id, entrypoint
        )));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if metadata.permissions().mode() & 0o111 == 0 {
            return Err(Error::new(format!(
                "runtime '{}' : entrypoint '{}' non exécutable",
                record.spec.id, entrypoint
            )));
        }
    }
    Ok(path)
}

/// Vérifie l'empreinte du seul entrypoint avant un lancement (contrôle rapide).
pub fn verify_entrypoint(store: &Store, record: &RuntimeRecord) -> Result<()> {
    let path = entrypoint_path(store, record)?;
    let entrypoint = record.spec.entrypoint.as_ref().ok_or_else(|| {
        Error::new(format!(
            "runtime '{}' : aucun entrypoint déclaré",
            record.spec.id
        ))
    })?;
    let spec = record.spec.file(entrypoint).ok_or_else(|| {
        Error::new(format!(
            "runtime '{}' : entrypoint '{}' absent du manifeste",
            record.spec.id, entrypoint
        ))
    })?;
    let metadata = fs::metadata(&path).map_err(|error| {
        Error::io(
            format!("runtime '{}' : inspection de l'entrypoint", record.spec.id),
            error,
        )
    })?;
    if let Some(size) = spec.size {
        if metadata.len() != size {
            return Err(Error::new(format!(
                "runtime '{}' : taille de l'entrypoint divergente",
                record.spec.id
            )));
        }
    }
    let digest = sha256_file(&path).map_err(|error| {
        Error::io(
            format!("runtime '{}' : empreinte de l'entrypoint", record.spec.id),
            error,
        )
    })?;
    let expected_sha = spec.sha256.as_deref().ok_or_else(|| {
        Error::new(format!(
            "runtime '{}' : empreinte absente pour l'entrypoint",
            record.spec.id
        ))
    })?;
    if digest != expected_sha {
        return Err(Error::new(format!(
            "runtime '{}' : empreinte de l'entrypoint divergente",
            record.spec.id
        )));
    }
    Ok(())
}

pub fn select(store: &Store, kind: RuntimeKind, id: &str, allow_experimental: bool) -> Result<()> {
    store.require_initialized()?;
    if !valid_id(id) {
        return Err(Error::new(format!(
            "identifiant de runtime invalide '{id}'"
        )));
    }
    let _state_lock = store.lock_state(LockMode::Exclusive)?;
    let _runtime_lock = store.lock_runtime(id, LockMode::Shared)?;
    let record = store
        .load_runtime(id)?
        .ok_or_else(|| Error::new(format!("runtime '{id}' non installé")))?;
    if record.spec.kind != kind {
        return Err(Error::new(format!(
            "runtime '{id}' de type '{}' incompatible avec la sélection '{}'",
            record.spec.kind.as_str(),
            kind.as_str()
        )));
    }
    if record.spec.qualification == Qualification::Experimental && !allow_experimental {
        return Err(Error::new(format!(
            "runtime '{id}' expérimental : sélection refusée sans --allow-experimental"
        )));
    }
    let mut config = store.load_config()?;
    config
        .selected
        .insert(kind.as_str().to_string(), id.to_string());
    store.save_config(&config)
}

pub fn remove(store: &Store, id: &str, force: bool) -> Result<Vec<String>> {
    store.require_initialized()?;
    if !valid_id(id) {
        return Err(Error::new(format!(
            "identifiant de runtime invalide '{id}'"
        )));
    }
    let _state_lock = store.lock_state(LockMode::Exclusive)?;
    let _runtime_lock = store.lock_runtime(id, LockMode::Exclusive)?;
    store
        .load_runtime(id)?
        .ok_or_else(|| Error::new(format!("runtime '{id}' non installé")))?;
    let mut config = store.load_config()?;
    let selected_kinds: Vec<String> = config
        .selected
        .iter()
        .filter(|(_, selected_id)| selected_id.as_str() == id)
        .map(|(kind, _)| kind.clone())
        .collect();
    if !selected_kinds.is_empty() && !force {
        return Err(Error::new(format!(
            "runtime '{id}' sélectionné pour {} : utiliser --force pour le désélectionner et le supprimer",
            selected_kinds.join(", ")
        )));
    }
    for kind in &selected_kinds {
        config.selected.remove(kind);
    }
    if !selected_kinds.is_empty() {
        store.save_config(&config)?;
    }
    let directory = store.runtime_dir(id);
    let metadata = fs::symlink_metadata(&directory)
        .map_err(|error| Error::io(format!("inspection de {}", directory.display()), error))?;
    if metadata.file_type().is_symlink() || !metadata.file_type().is_dir() {
        return Err(Error::new(format!(
            "runtime '{id}' : {} n'est pas un répertoire ordinaire",
            directory.display()
        )));
    }
    fs::remove_dir_all(&directory)
        .map_err(|error| Error::io(format!("suppression de {}", directory.display()), error))?;
    sync_dir(&store.runtimes_dir());
    Ok(selected_kinds)
}

pub fn list(store: &Store) -> Result<Vec<RuntimeSummary>> {
    store.require_initialized()?;
    let config = store.load_config()?;
    let directory = store.runtimes_dir();
    let entries = fs::read_dir(&directory)
        .map_err(|error| Error::io(format!("lecture de {}", directory.display()), error))?;
    let mut names = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|error| Error::io("parcours des runtimes", error))?;
        let name = match entry.file_name().into_string() {
            Ok(name) => name,
            Err(_) => continue,
        };
        if name.starts_with('.') {
            continue;
        }
        let metadata = fs::symlink_metadata(entry.path())
            .map_err(|error| Error::io(format!("inspection de '{name}'"), error))?;
        if metadata.file_type().is_symlink() || !metadata.file_type().is_dir() {
            continue;
        }
        if !entry.path().join("runtime.json").is_file() {
            continue;
        }
        names.push(name);
    }
    names.sort();
    let mut summaries = Vec::new();
    for id in names {
        let Some(record) = store.load_runtime(&id)? else {
            // Runtime supprimé concurremment entre le parcours et la lecture.
            continue;
        };
        let selected_for = config
            .selected
            .iter()
            .find(|(kind, selected_id)| {
                selected_id.as_str() == record.spec.id
                    && RuntimeKind::parse(kind) == Ok(record.spec.kind)
            })
            .and_then(|(kind, _)| RuntimeKind::parse(kind).ok());
        summaries.push(RuntimeSummary {
            id: record.spec.id.clone(),
            kind: record.spec.kind,
            version: record.spec.version.clone(),
            qualification: record.spec.qualification,
            selected_for,
            license: record.spec.license.clone(),
            source: record.spec.source.clone(),
        });
    }
    Ok(summaries)
}
