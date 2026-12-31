//! Génération d'un manifeste de runtime (schéma 2) à partir d'une
//! arborescence installée : empreintes, tailles, modes, liens symboliques
//! internes contrôlés, architecture et dépendances système déclarées.

use crate::error::{Error, Result};
use crate::manifest::{
    resolve_link_target, validate_rel_path, EntryKind, FileSpec, Qualification, RuntimeKind,
    RuntimeSpec,
};
use crate::sha256::sha256_file;
use std::fs;
use std::path::{Component, Path, PathBuf};

#[derive(Debug, Clone)]
pub struct GenerateOptions {
    pub id: String,
    pub kind: RuntimeKind,
    pub version: String,
    pub license: String,
    pub source: String,
    pub source_sha256: Option<String>,
    pub qualification: Qualification,
    pub entrypoint: Option<String>,
    pub architecture: Option<String>,
    pub system_dependencies: Vec<String>,
}

fn join_relative(root: &Path, relative: &str) -> PathBuf {
    let mut path = root.to_path_buf();
    for segment in relative.split('/') {
        path.push(segment);
    }
    path
}

fn relative_path(root: &Path, path: &Path) -> Result<String> {
    let relative = path
        .strip_prefix(root)
        .map_err(|_| Error::new(format!("chemin hors de la racine : {}", path.display())))?;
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

fn walk(root: &Path, current: &Path, files: &mut Vec<FileSpec>) -> Result<()> {
    let mut entries = Vec::new();
    let directory = fs::read_dir(current)
        .map_err(|error| Error::io(format!("lecture de {}", current.display()), error))?;
    for entry in directory {
        entries.push(entry.map_err(|error| Error::io("parcours du runtime", error))?);
    }
    entries.sort_by_key(|entry| entry.file_name());
    for entry in entries {
        let path = entry.path();
        let relative = relative_path(root, &path)?;
        validate_rel_path(&relative)?;
        let metadata = fs::symlink_metadata(&path)
            .map_err(|error| Error::io(format!("inspection de {}", path.display()), error))?;
        let file_type = metadata.file_type();
        if file_type.is_symlink() {
            let target = fs::read_link(&path)
                .map_err(|error| Error::io(format!("lecture du lien {}", path.display()), error))?;
            let target = target.to_str().ok_or_else(|| {
                Error::new(format!(
                    "cible de lien symbolique non UTF-8 : {}",
                    path.display()
                ))
            })?;
            resolve_link_target(&relative, target)?;
            files.push(FileSpec {
                path: relative,
                kind: EntryKind::Symlink,
                sha256: None,
                size: None,
                mode: None,
                target: Some(target.to_string()),
            });
        } else if file_type.is_dir() {
            walk(root, &path, files)?;
        } else if file_type.is_file() {
            let sha256 = sha256_file(&path)
                .map_err(|error| Error::io(format!("empreinte de {}", path.display()), error))?;
            #[cfg(unix)]
            let mode = {
                use std::os::unix::fs::PermissionsExt;
                Some(metadata.permissions().mode() & 0o777)
            };
            #[cfg(not(unix))]
            let mode = {
                let _ = &metadata;
                None
            };
            files.push(FileSpec {
                path: relative,
                kind: EntryKind::File,
                sha256: Some(sha256),
                size: Some(metadata.len()),
                mode,
                target: None,
            });
        } else {
            return Err(Error::new(format!(
                "type de fichier non pris en charge dans le runtime : {}",
                path.display()
            )));
        }
    }
    Ok(())
}

pub fn generate_runtime(root: &Path, options: &GenerateOptions) -> Result<RuntimeSpec> {
    let metadata = fs::symlink_metadata(root)
        .map_err(|error| Error::io(format!("inspection de {}", root.display()), error))?;
    if metadata.file_type().is_symlink() || !metadata.file_type().is_dir() {
        return Err(Error::new(format!(
            "{} : répertoire ordinaire attendu",
            root.display()
        )));
    }
    let canonical_root = fs::canonicalize(root)
        .map_err(|error| Error::io(format!("résolution de {}", root.display()), error))?;
    let mut files = Vec::new();
    walk(&canonical_root, &canonical_root, &mut files)?;
    if files.is_empty() {
        return Err(Error::new(format!(
            "{} : arborescence vide, aucun fichier à décrire",
            root.display()
        )));
    }
    files.sort_by(|left, right| left.path.cmp(&right.path));

    for file in &files {
        if file.kind == EntryKind::Symlink {
            let target = file.target.as_deref().unwrap_or_default();
            let resolved_relative = resolve_link_target(&file.path, target)?;
            let resolved_path = join_relative(&canonical_root, &resolved_relative);
            let metadata = fs::metadata(&resolved_path).map_err(|error| {
                Error::io(format!("cible du lien '{}' invalide", file.path), error)
            })?;
            if !metadata.is_file() && !metadata.is_dir() {
                return Err(Error::new(format!(
                    "cible du lien '{}' : type non pris en charge",
                    file.path
                )));
            }
            let canonical_target = fs::canonicalize(&resolved_path).map_err(|error| {
                Error::io(
                    format!("résolution de la cible du lien '{}'", file.path),
                    error,
                )
            })?;
            if !canonical_target.starts_with(&canonical_root) {
                return Err(Error::new(format!(
                    "lien '{}' : cible hors du runtime",
                    file.path
                )));
            }
        }
    }

    let spec = RuntimeSpec {
        id: options.id.clone(),
        kind: options.kind,
        version: options.version.clone(),
        license: options.license.clone(),
        source: options.source.clone(),
        source_sha256: options.source_sha256.clone(),
        architecture: options.architecture.clone(),
        qualification: options.qualification,
        entrypoint: options.entrypoint.clone(),
        system_dependencies: options.system_dependencies.clone(),
        files,
    };
    // Valide et normalise via le parseur de manifeste (identifiants, SHA-256,
    // modes, dépendances, entrypoint présent et ordinaire).
    RuntimeSpec::from_json(&spec.to_json())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::util::unique_nonce;
    use std::fs;

    fn temporary_directory(label: &str) -> PathBuf {
        let directory = std::env::temp_dir().join(format!(
            "wce-manifest-gen-{}-{}-{}",
            label,
            std::process::id(),
            unique_nonce()
        ));
        fs::create_dir_all(&directory).unwrap();
        directory
    }

    fn options(entrypoint: &str) -> GenerateOptions {
        GenerateOptions {
            id: "wine-test".to_string(),
            kind: RuntimeKind::Wine,
            version: "11.0".to_string(),
            license: "LGPL-2.1-or-later".to_string(),
            source: "https://example.invalid/wine.tar.xz".to_string(),
            source_sha256: Some("a".repeat(64)),
            qualification: Qualification::Experimental,
            entrypoint: Some(entrypoint.to_string()),
            architecture: Some("x86_64".to_string()),
            system_dependencies: vec!["libc.so.6".to_string()],
        }
    }

    #[test]
    fn generates_deterministic_manifest_with_modes() {
        let directory = temporary_directory("files");
        fs::create_dir_all(directory.join("bin")).unwrap();
        fs::create_dir_all(directory.join("lib/wine")).unwrap();
        let entrypoint = directory.join("bin").join("wine");
        fs::write(&entrypoint, b"#!/bin/sh\nexit 0\n").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&entrypoint, fs::Permissions::from_mode(0o755)).unwrap();
        }
        fs::write(directory.join("lib/wine/data.bin"), b"data").unwrap();

        let spec = generate_runtime(&directory, &options("bin/wine")).unwrap();
        assert_eq!(spec.id, "wine-test");
        assert_eq!(spec.architecture.as_deref(), Some("x86_64"));
        assert_eq!(spec.files.len(), 2);
        assert_eq!(spec.files[0].path, "bin/wine");
        assert_eq!(spec.files[1].path, "lib/wine/data.bin");
        #[cfg(unix)]
        assert_eq!(spec.files[0].mode, Some(0o755));
        let second = generate_runtime(&directory, &options("bin/wine")).unwrap();
        assert_eq!(spec, second);
        let _ = fs::remove_dir_all(&directory);
    }

    #[cfg(unix)]
    #[test]
    fn includes_internal_symlinks_and_rejects_escaping_ones() {
        use std::os::unix::fs::symlink;
        let directory = temporary_directory("links");
        fs::create_dir_all(directory.join("bin")).unwrap();
        fs::create_dir_all(directory.join("lib")).unwrap();
        fs::write(directory.join("bin/wine"), b"binary").unwrap();
        symlink("wine", directory.join("bin/wine64")).unwrap();
        let spec = generate_runtime(&directory, &options("bin/wine")).unwrap();
        let link = spec.files.iter().find(|f| f.path == "bin/wine64").unwrap();
        assert_eq!(link.kind, EntryKind::Symlink);
        assert_eq!(link.target.as_deref(), Some("wine"));

        symlink("../../../outside", directory.join("lib/escape")).unwrap();
        assert!(generate_runtime(&directory, &options("bin/wine")).is_err());
        let _ = fs::remove_dir_all(&directory);
    }
}
