//! Manifeste de runtime WCE : description versionnée, licenciée et digestée
//! des composants (Wine, DXVK, VKD3D-Proton) importés localement.
//!
//! Schéma 2 : fichiers avec mode, liens symboliques internes contrôlés,
//! architecture, empreinte de source et dépendances système déclarées
//! (bibliothèques de l'hôte non copiées dans le runtime). Les manifestes de
//! schéma 1 restent acceptés.

use crate::error::{Error, Result};
use crate::ids::valid_id;
use crate::json::Json;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

pub const SCHEMA_VERSION: i64 = 2;
const MIN_SCHEMA_VERSION: i64 = 1;
const MAX_MANIFEST_BYTES: u64 = 4 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum RuntimeKind {
    Wine,
    Dxvk,
    Vkd3dProton,
}

impl RuntimeKind {
    pub const ALL: [RuntimeKind; 3] = [
        RuntimeKind::Wine,
        RuntimeKind::Dxvk,
        RuntimeKind::Vkd3dProton,
    ];

    pub fn parse(value: &str) -> Result<Self> {
        match value {
            "wine" => Ok(RuntimeKind::Wine),
            "dxvk" => Ok(RuntimeKind::Dxvk),
            "vkd3d-proton" => Ok(RuntimeKind::Vkd3dProton),
            other => Err(Error::new(format!(
                "type de runtime inconnu '{}' (attendu : wine, dxvk ou vkd3d-proton)",
                other
            ))),
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            RuntimeKind::Wine => "wine",
            RuntimeKind::Dxvk => "dxvk",
            RuntimeKind::Vkd3dProton => "vkd3d-proton",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Qualification {
    Qualified,
    Experimental,
}

impl Qualification {
    pub fn parse(value: &str) -> Result<Self> {
        match value {
            "qualified" => Ok(Qualification::Qualified),
            "experimental" => Ok(Qualification::Experimental),
            other => Err(Error::new(format!(
                "qualification inconnue '{}' (attendu : qualified ou experimental)",
                other
            ))),
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Qualification::Qualified => "qualified",
            Qualification::Experimental => "experimental",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryKind {
    File,
    Symlink,
}

impl EntryKind {
    pub fn parse(value: &str) -> Result<Self> {
        match value {
            "file" => Ok(EntryKind::File),
            "symlink" => Ok(EntryKind::Symlink),
            other => Err(Error::new(format!(
                "type d'entrée inconnu '{other}' (attendu : file ou symlink)"
            ))),
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            EntryKind::File => "file",
            EntryKind::Symlink => "symlink",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileSpec {
    pub path: String,
    pub kind: EntryKind,
    pub sha256: Option<String>,
    pub size: Option<u64>,
    pub mode: Option<u32>,
    pub target: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeSpec {
    pub id: String,
    pub kind: RuntimeKind,
    pub version: String,
    pub license: String,
    pub source: String,
    pub source_sha256: Option<String>,
    pub architecture: Option<String>,
    pub qualification: Qualification,
    pub entrypoint: Option<String>,
    pub system_dependencies: Vec<String>,
    pub files: Vec<FileSpec>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Manifest {
    pub runtimes: Vec<RuntimeSpec>,
}

pub fn validate_rel_path(path: &str) -> Result<()> {
    if path.is_empty() || path.len() > 1024 {
        return Err(Error::new("chemin de fichier vide ou trop long"));
    }
    if path.starts_with('/') || path.ends_with('/') {
        return Err(Error::new(format!(
            "chemin absolu ou terminé par '/' refusé : '{path}'"
        )));
    }
    if path.contains('\\') || path.contains('\0') || path.contains(':') {
        return Err(Error::new(format!(
            "chemin contenant un séparateur interdit ou ':' refusé : '{path}'"
        )));
    }
    if path.chars().any(|character| character.is_control()) {
        return Err(Error::new(format!(
            "caractère de contrôle refusé dans '{path}'"
        )));
    }
    for segment in path.split('/') {
        if segment.is_empty() || segment == "." || segment == ".." {
            return Err(Error::new(format!(
                "segment de chemin interdit ('{segment}') dans '{path}'"
            )));
        }
        if segment.len() > 255 {
            return Err(Error::new(format!(
                "segment de chemin trop long dans '{path}'"
            )));
        }
    }
    Ok(())
}

/// Vérifie qu'une cible de lien symbolique relative reste dans le runtime et
/// retourne le chemin normalisé (relatif à la racine du runtime).
pub fn resolve_link_target(link_path: &str, target: &str) -> Result<String> {
    if target.is_empty() || target.len() > 1024 {
        return Err(Error::new("cible de lien symbolique vide ou trop longue"));
    }
    if target.starts_with('/')
        || target.contains('\\')
        || target.contains('\0')
        || target.contains(':')
    {
        return Err(Error::new(format!(
            "cible de lien symbolique absolue ou interdite refusée : '{target}'"
        )));
    }
    if target.chars().any(|character| character.is_control()) {
        return Err(Error::new(format!(
            "caractère de contrôle refusé dans la cible '{target}'"
        )));
    }
    let mut stack: Vec<&str> = link_path.split('/').collect();
    stack.pop();
    for segment in target.split('/') {
        match segment {
            "" => {
                return Err(Error::new(format!(
                    "segment vide refusé dans la cible '{target}'"
                )))
            }
            "." => {}
            ".." => {
                if stack.pop().is_none() {
                    return Err(Error::new(format!(
                        "cible de lien symbolique hors du runtime : '{target}'"
                    )));
                }
            }
            other => {
                if other.len() > 255 {
                    return Err(Error::new(format!(
                        "segment trop long dans la cible '{target}'"
                    )));
                }
                stack.push(other);
            }
        }
    }
    if stack.is_empty() {
        return Err(Error::new(format!(
            "cible de lien symbolique invalide : '{target}'"
        )));
    }
    Ok(stack.join("/"))
}

fn normalize_sha256(value: &str, context: &str) -> Result<String> {
    if value.len() != 64 || !value.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(Error::new(format!(
            "{context} : empreinte SHA-256 invalide (64 caractères hexadécimaux attendus)"
        )));
    }
    Ok(value.to_ascii_lowercase())
}

fn parse_mode(value: &str, context: &str) -> Result<u32> {
    if !(3..=4).contains(&value.len()) || !value.bytes().all(|byte| matches!(byte, b'0'..=b'7')) {
        return Err(Error::new(format!(
            "{context} : mode invalide '{value}' (octal, ex. 0755)"
        )));
    }
    let mode = u32::from_str_radix(value, 8)
        .map_err(|_| Error::new(format!("{context} : mode invalide '{value}'")))?;
    if mode > 0o7777 {
        return Err(Error::new(format!(
            "{context} : mode hors limites '{value}'"
        )));
    }
    Ok(mode)
}

fn validate_system_dependency(value: &str, context: &str) -> Result<()> {
    if value.is_empty()
        || value.len() > 128
        || !value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'+' | b'-'))
    {
        return Err(Error::new(format!(
            "{context} : dépendance système invalide '{value}'"
        )));
    }
    Ok(())
}

fn check_keys(object: &BTreeMap<String, Json>, allowed: &[&str], context: &str) -> Result<()> {
    for key in object.keys() {
        if !allowed.contains(&key.as_str()) {
            return Err(Error::new(format!("{context} : champ inconnu '{}'", key)));
        }
    }
    Ok(())
}

fn expect_object<'a>(value: &'a Json, context: &str) -> Result<&'a BTreeMap<String, Json>> {
    value
        .as_object()
        .ok_or_else(|| Error::new(format!("{context} : objet JSON attendu")))
}

fn require_str<'a>(
    object: &'a BTreeMap<String, Json>,
    key: &str,
    context: &str,
) -> Result<&'a str> {
    match object.get(key) {
        Some(Json::Str(value)) => Ok(value),
        Some(_) => Err(Error::new(format!(
            "{context} : '{key}' doit être une chaîne"
        ))),
        None => Err(Error::new(format!(
            "{context} : champ requis '{key}' manquant"
        ))),
    }
}

fn optional_str<'a>(
    object: &'a BTreeMap<String, Json>,
    key: &str,
    context: &str,
) -> Result<Option<&'a str>> {
    match object.get(key) {
        None | Some(Json::Null) => Ok(None),
        Some(Json::Str(value)) => Ok(Some(value)),
        Some(_) => Err(Error::new(format!(
            "{context} : '{key}' doit être une chaîne ou null"
        ))),
    }
}

impl RuntimeSpec {
    pub fn is_experimental(&self) -> bool {
        self.qualification == Qualification::Experimental
    }

    pub fn file(&self, path: &str) -> Option<&FileSpec> {
        self.files.iter().find(|file| file.path == path)
    }

    pub fn from_json(value: &Json) -> Result<Self> {
        let object = expect_object(value, "runtime")?;
        check_keys(
            object,
            &[
                "id",
                "kind",
                "version",
                "license",
                "source",
                "source_sha256",
                "architecture",
                "qualification",
                "entrypoint",
                "system_dependencies",
                "files",
            ],
            "runtime",
        )?;
        let id = require_str(object, "id", "runtime")?.to_string();
        if !valid_id(&id) {
            return Err(Error::new(format!(
                "identifiant de runtime invalide '{id}'"
            )));
        }
        let context = format!("runtime '{id}'");
        let kind = RuntimeKind::parse(require_str(object, "kind", &context)?)?;
        let version = require_str(object, "version", &context)?.to_string();
        if version.trim().is_empty()
            || version.len() > 128
            || version.chars().any(|character| character.is_control())
        {
            return Err(Error::new(format!("{context} : version invalide")));
        }
        let license = require_str(object, "license", &context)?.to_string();
        if license.trim().is_empty()
            || license.len() > 256
            || license.chars().any(|character| character.is_control())
        {
            return Err(Error::new(format!("{context} : licence invalide")));
        }
        let source = require_str(object, "source", &context)?.to_string();
        if !source.starts_with("https://")
            || source.len() <= 8
            || source
                .chars()
                .any(|character| character.is_whitespace() || character.is_control())
        {
            return Err(Error::new(format!(
                "{context} : source de provenance https:// requise"
            )));
        }
        let source_sha256 = match optional_str(object, "source_sha256", &context)? {
            Some(value) => Some(normalize_sha256(value, &context)?),
            None => None,
        };
        let architecture = match optional_str(object, "architecture", &context)? {
            Some(value) => {
                if value.is_empty()
                    || value.len() > 32
                    || !value.bytes().all(|byte| {
                        byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_'
                    })
                {
                    return Err(Error::new(format!(
                        "{context} : architecture invalide '{value}'"
                    )));
                }
                Some(value.to_string())
            }
            None => None,
        };
        let qualification = Qualification::parse(require_str(object, "qualification", &context)?)?;
        let entrypoint = optional_str(object, "entrypoint", &context)?.map(str::to_string);
        if let Some(entrypoint) = &entrypoint {
            validate_rel_path(entrypoint).map_err(|error| {
                Error::new(format!(
                    "{context} : entrypoint invalide : {}",
                    error.message()
                ))
            })?;
        }

        let mut system_dependencies = Vec::new();
        match object.get("system_dependencies") {
            None | Some(Json::Null) => {}
            Some(Json::Array(values)) => {
                let mut seen = BTreeSet::new();
                if values.len() > 512 {
                    return Err(Error::new(format!(
                        "{context} : trop de dépendances système"
                    )));
                }
                for value in values {
                    let dependency = value.as_str().ok_or_else(|| {
                        Error::new(format!(
                            "{context} : 'system_dependencies' doit contenir des chaînes"
                        ))
                    })?;
                    validate_system_dependency(dependency, &context)?;
                    if !seen.insert(dependency.to_string()) {
                        return Err(Error::new(format!(
                            "{context} : dépendance système dupliquée '{dependency}'"
                        )));
                    }
                    system_dependencies.push(dependency.to_string());
                }
            }
            Some(_) => {
                return Err(Error::new(format!(
                    "{context} : 'system_dependencies' doit être un tableau"
                )))
            }
        }

        let files_value = object
            .get("files")
            .ok_or_else(|| Error::new(format!("{context} : champ requis 'files' manquant")))?;
        let files_array = files_value
            .as_array()
            .ok_or_else(|| Error::new(format!("{context} : 'files' doit être un tableau")))?;
        if files_array.is_empty() {
            return Err(Error::new(format!(
                "{context} : 'files' ne peut pas être vide"
            )));
        }
        let mut files = Vec::with_capacity(files_array.len());
        let mut seen_paths = BTreeSet::new();
        for file_value in files_array {
            let file_object = expect_object(file_value, &context)?;
            check_keys(
                file_object,
                &["path", "type", "sha256", "size", "mode", "target"],
                &context,
            )?;
            let path = require_str(file_object, "path", &context)?.to_string();
            validate_rel_path(&path)
                .map_err(|error| Error::new(format!("{context} : {}", error.message())))?;
            if !seen_paths.insert(path.clone()) {
                return Err(Error::new(format!(
                    "{context} : chemin dupliqué dans 'files' : '{path}'"
                )));
            }
            let kind = match file_object.get("type") {
                None | Some(Json::Null) => EntryKind::File,
                Some(Json::Str(value)) => EntryKind::parse(value)?,
                Some(_) => {
                    return Err(Error::new(format!(
                        "{context} : 'type' doit être une chaîne"
                    )))
                }
            };
            match kind {
                EntryKind::File => {
                    if file_object.get("target").is_some() {
                        return Err(Error::new(format!(
                            "{context} : 'target' interdit pour un fichier ('{path}')"
                        )));
                    }
                    let sha256 =
                        normalize_sha256(require_str(file_object, "sha256", &context)?, &context)?;
                    let size = match file_object.get("size") {
                        None | Some(Json::Null) => None,
                        Some(Json::Int(size)) if *size >= 0 => Some(*size as u64),
                        Some(_) => {
                            return Err(Error::new(format!(
                                "{context} : 'size' doit être un entier positif ou null"
                            )))
                        }
                    };
                    let mode = match file_object.get("mode") {
                        None | Some(Json::Null) => None,
                        Some(Json::Str(value)) => Some(parse_mode(value, &context)?),
                        Some(_) => {
                            return Err(Error::new(format!(
                                "{context} : 'mode' doit être une chaîne octale ou null"
                            )))
                        }
                    };
                    files.push(FileSpec {
                        path,
                        kind,
                        sha256: Some(sha256),
                        size,
                        mode,
                        target: None,
                    });
                }
                EntryKind::Symlink => {
                    for forbidden in ["sha256", "size", "mode"] {
                        if file_object.get(forbidden).is_some() {
                            return Err(Error::new(format!(
                                "{context} : '{forbidden}' interdit pour un lien symbolique ('{path}')"
                            )));
                        }
                    }
                    let target = require_str(file_object, "target", &context)?.to_string();
                    resolve_link_target(&path, &target)
                        .map_err(|error| Error::new(format!("{context} : {}", error.message())))?;
                    files.push(FileSpec {
                        path,
                        kind,
                        sha256: None,
                        size: None,
                        mode: None,
                        target: Some(target),
                    });
                }
            }
        }
        if kind == RuntimeKind::Wine && entrypoint.is_none() {
            return Err(Error::new(format!(
                "{context} : un runtime Wine doit déclarer un entrypoint"
            )));
        }
        if let Some(entrypoint) = &entrypoint {
            match files.iter().find(|file| &file.path == entrypoint) {
                Some(entry) if entry.kind == EntryKind::File => {}
                Some(_) => {
                    return Err(Error::new(format!(
                        "{context} : entrypoint '{entrypoint}' doit être un fichier ordinaire, pas un lien symbolique"
                    )))
                }
                None => {
                    return Err(Error::new(format!(
                        "{context} : entrypoint '{entrypoint}' absent de 'files'"
                    )))
                }
            }
        }
        Ok(Self {
            id,
            kind,
            version,
            license,
            source,
            source_sha256,
            architecture,
            qualification,
            entrypoint,
            system_dependencies,
            files,
        })
    }

    pub fn to_json(&self) -> Json {
        let files: Vec<Json> = self
            .files
            .iter()
            .map(|file| match file.kind {
                EntryKind::File => Json::obj([
                    ("path", Json::Str(file.path.clone())),
                    ("type", Json::Str("file".to_string())),
                    ("sha256", Json::Str(file.sha256.clone().unwrap_or_default())),
                    (
                        "size",
                        file.size.map_or(Json::Null, |size| Json::Int(size as i64)),
                    ),
                    (
                        "mode",
                        file.mode
                            .map_or(Json::Null, |mode| Json::Str(format!("{mode:04o}"))),
                    ),
                ]),
                EntryKind::Symlink => Json::obj([
                    ("path", Json::Str(file.path.clone())),
                    ("type", Json::Str("symlink".to_string())),
                    ("target", Json::Str(file.target.clone().unwrap_or_default())),
                ]),
            })
            .collect();
        Json::obj([
            ("id", Json::Str(self.id.clone())),
            ("kind", Json::Str(self.kind.as_str().to_string())),
            ("version", Json::Str(self.version.clone())),
            ("license", Json::Str(self.license.clone())),
            ("source", Json::Str(self.source.clone())),
            (
                "source_sha256",
                self.source_sha256
                    .as_ref()
                    .map_or(Json::Null, |value| Json::Str(value.clone())),
            ),
            (
                "architecture",
                self.architecture
                    .as_ref()
                    .map_or(Json::Null, |value| Json::Str(value.clone())),
            ),
            (
                "qualification",
                Json::Str(self.qualification.as_str().to_string()),
            ),
            (
                "entrypoint",
                self.entrypoint
                    .as_ref()
                    .map_or(Json::Null, |value| Json::Str(value.clone())),
            ),
            (
                "system_dependencies",
                Json::Array(
                    self.system_dependencies
                        .iter()
                        .cloned()
                        .map(Json::Str)
                        .collect(),
                ),
            ),
            ("files", Json::Array(files)),
        ])
    }
}

impl Manifest {
    pub fn from_json(value: &Json) -> Result<Self> {
        let object = expect_object(value, "manifeste")?;
        check_keys(object, &["schema_version", "runtimes"], "manifeste")?;
        match object.get("schema_version") {
            Some(Json::Int(version)) if (MIN_SCHEMA_VERSION..=SCHEMA_VERSION).contains(version) => {
            }
            Some(Json::Int(version)) => {
                return Err(Error::new(format!(
                    "manifeste : version de schéma non prise en charge ({version})"
                )))
            }
            Some(_) => {
                return Err(Error::new(
                    "manifeste : 'schema_version' doit être un entier",
                ))
            }
            None => {
                return Err(Error::new(
                    "manifeste : champ requis 'schema_version' manquant",
                ))
            }
        }
        let runtimes_value = object
            .get("runtimes")
            .ok_or_else(|| Error::new("manifeste : champ requis 'runtimes' manquant"))?;
        let runtimes_array = runtimes_value
            .as_array()
            .ok_or_else(|| Error::new("manifeste : 'runtimes' doit être un tableau"))?;
        let mut runtimes = Vec::with_capacity(runtimes_array.len());
        let mut seen = BTreeSet::new();
        for runtime in runtimes_array {
            let spec = RuntimeSpec::from_json(runtime)?;
            if !seen.insert(spec.id.clone()) {
                return Err(Error::new(format!(
                    "manifeste : identifiant de runtime dupliqué '{}'",
                    spec.id
                )));
            }
            runtimes.push(spec);
        }
        Ok(Self { runtimes })
    }

    pub fn to_json(&self) -> Json {
        Json::obj([
            ("schema_version", Json::Int(SCHEMA_VERSION)),
            (
                "runtimes",
                Json::Array(self.runtimes.iter().map(RuntimeSpec::to_json).collect()),
            ),
        ])
    }
}

pub fn load_manifest(path: &Path) -> Result<Manifest> {
    let metadata = fs::metadata(path)
        .map_err(|error| Error::io(format!("lecture du manifeste {}", path.display()), error))?;
    if !metadata.is_file() {
        return Err(Error::new(format!(
            "manifeste {} : fichier ordinaire attendu",
            path.display()
        )));
    }
    if metadata.len() > MAX_MANIFEST_BYTES {
        return Err(Error::new(format!(
            "manifeste {} : taille maximale dépassée ({} octets)",
            path.display(),
            MAX_MANIFEST_BYTES
        )));
    }
    let text = fs::read_to_string(path)
        .map_err(|error| Error::io(format!("lecture du manifeste {}", path.display()), error))?;
    let value = Json::parse(&text).map_err(|error| {
        Error::new(format!(
            "manifeste {} : JSON invalide : {}",
            path.display(),
            error
        ))
    })?;
    Manifest::from_json(&value)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn valid_manifest() -> Json {
        Json::obj([
            ("schema_version", Json::Int(1)),
            (
                "runtimes",
                Json::Array(vec![Json::obj([
                    ("id", Json::Str("wine-11.0-test".to_string())),
                    ("kind", Json::Str("wine".to_string())),
                    ("version", Json::Str("11.0".to_string())),
                    ("license", Json::Str("LGPL-2.1-or-later".to_string())),
                    (
                        "source",
                        Json::Str("https://example.invalid/wine".to_string()),
                    ),
                    ("qualification", Json::Str("qualified".to_string())),
                    ("entrypoint", Json::Str("bin/wine".to_string())),
                    (
                        "files",
                        Json::Array(vec![Json::obj([
                            ("path", Json::Str("bin/wine".to_string())),
                            ("sha256", Json::Str("A".repeat(64))),
                            ("size", Json::Int(12)),
                        ])]),
                    ),
                ])]),
            ),
        ])
    }

    fn v2_manifest() -> Json {
        Json::obj([
            ("schema_version", Json::Int(2)),
            (
                "runtimes",
                Json::Array(vec![Json::obj([
                    ("id", Json::Str("wine-11.0-x86_64".to_string())),
                    ("kind", Json::Str("wine".to_string())),
                    ("version", Json::Str("11.0".to_string())),
                    ("license", Json::Str("LGPL-2.1-or-later".to_string())),
                    (
                        "source",
                        Json::Str(
                            "https://dl.winehq.org/wine/source/11.0/wine-11.0.tar.xz".to_string(),
                        ),
                    ),
                    ("source_sha256", Json::Str("B".repeat(64))),
                    ("architecture", Json::Str("x86_64".to_string())),
                    ("qualification", Json::Str("experimental".to_string())),
                    ("entrypoint", Json::Str("bin/wine".to_string())),
                    (
                        "system_dependencies",
                        Json::Array(vec![
                            Json::Str("libc.so.6".to_string()),
                            Json::Str("libX11.so.6".to_string()),
                        ]),
                    ),
                    (
                        "files",
                        Json::Array(vec![
                            Json::obj([
                                ("path", Json::Str("bin/wine".to_string())),
                                ("type", Json::Str("file".to_string())),
                                ("sha256", Json::Str("A".repeat(64))),
                                ("size", Json::Int(12)),
                                ("mode", Json::Str("0755".to_string())),
                            ]),
                            Json::obj([
                                ("path", Json::Str("lib/wine/link".to_string())),
                                ("type", Json::Str("symlink".to_string())),
                                ("target", Json::Str("wine.so".to_string())),
                            ]),
                        ]),
                    ),
                ])]),
            ),
        ])
    }

    #[test]
    fn parses_and_roundtrips_v1() {
        let manifest = Manifest::from_json(&valid_manifest()).unwrap();
        assert_eq!(manifest.runtimes.len(), 1);
        let file = &manifest.runtimes[0].files[0];
        assert_eq!(file.kind, EntryKind::File);
        assert_eq!(file.sha256.as_deref(), Some("a".repeat(64).as_str()));
        assert_eq!(file.mode, None);
        let emitted = manifest.to_json();
        assert_eq!(
            emitted.get("schema_version").and_then(Json::as_i64),
            Some(2)
        );
        let roundtrip = Manifest::from_json(&emitted).unwrap();
        assert_eq!(roundtrip, manifest);
    }

    #[test]
    fn parses_v2_symlinks_modes_and_system_dependencies() {
        let manifest = Manifest::from_json(&v2_manifest()).unwrap();
        let runtime = &manifest.runtimes[0];
        assert_eq!(runtime.architecture.as_deref(), Some("x86_64"));
        assert_eq!(
            runtime.source_sha256.as_deref(),
            Some("b".repeat(64).as_str())
        );
        assert_eq!(
            runtime.system_dependencies,
            vec!["libc.so.6".to_string(), "libX11.so.6".to_string()]
        );
        assert_eq!(runtime.files[0].mode, Some(0o755));
        assert_eq!(runtime.files[1].kind, EntryKind::Symlink);
        assert_eq!(runtime.files[1].target.as_deref(), Some("wine.so"));
        let roundtrip = RuntimeSpec::from_json(&runtime.to_json()).unwrap();
        assert_eq!(&roundtrip, runtime);
    }

    #[test]
    fn resolves_relative_links_inside_runtime() {
        assert_eq!(
            resolve_link_target("lib/wine/x86_64-unix/wine", "../../../bin/wine").unwrap(),
            "bin/wine"
        );
        assert_eq!(
            resolve_link_target("bin/wine64", "wine").unwrap(),
            "bin/wine"
        );
    }

    #[test]
    fn rejects_unsafe_symlinks_and_invalid_v2_fields() {
        let mut value = v2_manifest();
        if let Json::Object(root) = &mut value {
            if let Some(Json::Array(runtimes)) = root.get_mut("runtimes") {
                if let Json::Object(runtime) = &mut runtimes[0] {
                    if let Some(Json::Array(files)) = runtime.get_mut("files") {
                        if let Json::Object(link) = &mut files[1] {
                            link.insert(
                                "target".to_string(),
                                Json::Str("../../../etc/passwd".into()),
                            );
                        }
                    }
                }
            }
        }
        assert!(Manifest::from_json(&value).is_err());

        let mut value = v2_manifest();
        if let Json::Object(root) = &mut value {
            if let Some(Json::Array(runtimes)) = root.get_mut("runtimes") {
                if let Json::Object(runtime) = &mut runtimes[0] {
                    runtime.insert(
                        "system_dependencies".to_string(),
                        Json::Array(vec![Json::Str("lib c".into())]),
                    );
                }
            }
        }
        assert!(Manifest::from_json(&value).is_err());

        let mut value = v2_manifest();
        if let Json::Object(root) = &mut value {
            if let Some(Json::Array(runtimes)) = root.get_mut("runtimes") {
                if let Json::Object(runtime) = &mut runtimes[0] {
                    runtime.insert("entrypoint".to_string(), Json::Str("lib/wine/link".into()));
                }
            }
        }
        assert!(Manifest::from_json(&value).is_err());

        let mut value = v2_manifest();
        if let Json::Object(root) = &mut value {
            root.insert("schema_version".to_string(), Json::Int(3));
        }
        assert!(Manifest::from_json(&value).is_err());
    }

    #[test]
    fn rejects_bad_hashes_paths_and_fields() {
        let mut missing = valid_manifest();
        if let Json::Object(root) = &mut missing {
            if let Some(Json::Array(runtimes)) = root.get_mut("runtimes") {
                if let Json::Object(runtime) = &mut runtimes[0] {
                    runtime.insert("entrypoint".to_string(), Json::Null);
                }
            }
        }
        assert!(Manifest::from_json(&missing).is_err());

        let mut traversal = valid_manifest();
        if let Json::Object(root) = &mut traversal {
            if let Some(Json::Array(runtimes)) = root.get_mut("runtimes") {
                if let Json::Object(runtime) = &mut runtimes[0] {
                    if let Some(Json::Array(files)) = runtime.get_mut("files") {
                        if let Json::Object(file) = &mut files[0] {
                            file.insert("path".to_string(), Json::Str("../evil".to_string()));
                        }
                    }
                }
            }
        }
        assert!(Manifest::from_json(&traversal).is_err());

        let mut unknown = valid_manifest();
        if let Json::Object(root) = &mut unknown {
            if let Some(Json::Array(runtimes)) = root.get_mut("runtimes") {
                if let Json::Object(runtime) = &mut runtimes[0] {
                    runtime.insert("extra".to_string(), Json::Bool(true));
                }
            }
        }
        assert!(Manifest::from_json(&unknown).is_err());

        let mut bad_hash = valid_manifest();
        if let Json::Object(root) = &mut bad_hash {
            if let Some(Json::Array(runtimes)) = root.get_mut("runtimes") {
                if let Json::Object(runtime) = &mut runtimes[0] {
                    if let Some(Json::Array(files)) = runtime.get_mut("files") {
                        if let Json::Object(file) = &mut files[0] {
                            file.insert("sha256".to_string(), Json::Str("xyz".to_string()));
                        }
                    }
                }
            }
        }
        assert!(Manifest::from_json(&bad_hash).is_err());
    }

    #[test]
    fn rejects_duplicate_ids_and_paths() {
        let base = Manifest::from_json(&valid_manifest()).unwrap();
        let duplicated = Json::obj([
            ("schema_version", Json::Int(1)),
            (
                "runtimes",
                Json::Array(vec![base.runtimes[0].to_json(), base.runtimes[0].to_json()]),
            ),
        ]);
        assert!(Manifest::from_json(&duplicated).is_err());

        let mut spec = base.runtimes[0].clone();
        spec.files.push(spec.files[0].clone());
        let duplicated_file = Json::obj([
            ("schema_version", Json::Int(2)),
            ("runtimes", Json::Array(vec![spec.to_json()])),
        ]);
        assert!(Manifest::from_json(&duplicated_file).is_err());
    }

    #[test]
    fn validates_relative_paths_and_modes() {
        assert!(validate_rel_path("bin/wine").is_ok());
        assert!(validate_rel_path("share/wine/ntdll.dll").is_ok());
        for path in [
            "",
            "/etc/passwd",
            "../x",
            "a/../b",
            "a//b",
            "a/",
            "C:/x",
            "a\\b",
            "a/./b",
        ] {
            assert!(validate_rel_path(path).is_err(), "{path:?}");
        }
        assert_eq!(parse_mode("755", "test").unwrap(), 0o755);
        assert_eq!(parse_mode("0755", "test").unwrap(), 0o755);
        assert!(parse_mode("999", "test").is_err());
        assert!(parse_mode("75", "test").is_err());
    }
}
