//! État persistant du contrôleur WCE : configuration, runtimes installés,
//! profils d'applications et racine des préfixes isolés.

use crate::error::{Error, Result};
use crate::ids::valid_id;
use crate::json::Json;
use crate::lock::{LockGuard, LockMode};
use crate::manifest::{RuntimeKind, RuntimeSpec};
use crate::util::atomic_write;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

const RECORD_SCHEMA_VERSION: i64 = 1;
const MAX_RECORD_BYTES: u64 = 8 * 1024 * 1024;

pub const PREFIXES_DIR: &str = "prefixes";
pub const RUNTIMES_DIR: &str = "runtimes";
pub const APPS_DIR: &str = "apps";
pub const LOGS_DIR: &str = "logs";
pub const LOCKS_DIR: &str = "locks";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InitReport {
    pub root: PathBuf,
    pub created_config: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Store {
    root: PathBuf,
}

impl Store {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    pub fn default_root() -> Result<PathBuf> {
        if let Some(value) = std::env::var_os("WCE_DATA_DIR") {
            if !value.is_empty() {
                return Ok(PathBuf::from(value));
            }
        }
        #[cfg(unix)]
        {
            if let Some(value) = std::env::var_os("XDG_DATA_HOME") {
                if !value.is_empty() {
                    return Ok(PathBuf::from(value).join("archios").join("wce"));
                }
            }
            if let Some(value) = std::env::var_os("HOME") {
                if !value.is_empty() {
                    return Ok(PathBuf::from(value)
                        .join(".local")
                        .join("share")
                        .join("archios")
                        .join("wce"));
                }
            }
        }
        #[cfg(windows)]
        {
            if let Some(value) = std::env::var_os("LOCALAPPDATA") {
                if !value.is_empty() {
                    return Ok(PathBuf::from(value).join("ArchiOS").join("WCE"));
                }
            }
            if let Some(value) = std::env::var_os("USERPROFILE") {
                if !value.is_empty() {
                    return Ok(PathBuf::from(value).join(".archios").join("wce"));
                }
            }
        }
        Err(Error::new(
            "répertoire de données introuvable : définir --data-dir ou WCE_DATA_DIR",
        ))
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn config_path(&self) -> PathBuf {
        self.root.join("config.json")
    }

    pub fn runtimes_dir(&self) -> PathBuf {
        self.root.join(RUNTIMES_DIR)
    }

    pub fn prefixes_dir(&self) -> PathBuf {
        self.root.join(PREFIXES_DIR)
    }

    pub fn apps_dir(&self) -> PathBuf {
        self.root.join(APPS_DIR)
    }

    pub fn logs_dir(&self) -> PathBuf {
        self.root.join(LOGS_DIR)
    }

    pub fn locks_dir(&self) -> PathBuf {
        self.root.join(LOCKS_DIR)
    }

    pub fn runtime_dir(&self, id: &str) -> PathBuf {
        self.runtimes_dir().join(id)
    }

    pub fn runtime_record_path(&self, id: &str) -> PathBuf {
        self.runtime_dir(id).join("runtime.json")
    }

    pub fn runtime_tree_dir(&self, id: &str) -> PathBuf {
        self.runtime_dir(id).join("tree")
    }

    pub fn prefix_dir(&self, id: &str) -> PathBuf {
        self.prefixes_dir().join(id)
    }

    pub fn app_path(&self, id: &str) -> PathBuf {
        self.apps_dir().join(format!("{id}.json"))
    }

    fn try_lock_named(&self, name: &str, mode: LockMode) -> Result<Option<LockGuard>> {
        let directory = self.locks_dir();
        match fs::symlink_metadata(&directory) {
            Ok(metadata) => {
                if metadata.file_type().is_symlink() || !metadata.file_type().is_dir() {
                    return Err(Error::new(format!(
                        "{} : répertoire de verrous invalide",
                        directory.display()
                    )));
                }
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                fs::create_dir_all(&directory).map_err(|error| {
                    Error::io(format!("création de {}", directory.display()), error)
                })?;
            }
            Err(error) => {
                return Err(Error::io(
                    format!("inspection de {}", directory.display()),
                    error,
                ))
            }
        }
        LockGuard::try_acquire(&directory.join(format!("{name}.lock")), mode)
    }

    pub fn try_lock_state(&self, mode: LockMode) -> Result<Option<LockGuard>> {
        self.try_lock_named("state", mode)
    }

    pub fn lock_state(&self, mode: LockMode) -> Result<LockGuard> {
        self.try_lock_state(mode)?.ok_or_else(|| {
            Error::new("une autre opération WCE est en cours (verrou d'état occupé)")
        })
    }

    pub fn try_lock_app(&self, id: &str, mode: LockMode) -> Result<Option<LockGuard>> {
        if !valid_id(id) {
            return Err(Error::new(format!(
                "identifiant d'application invalide '{id}'"
            )));
        }
        self.try_lock_named(&format!("app-{id}"), mode)
    }

    pub fn lock_app(&self, id: &str, mode: LockMode) -> Result<LockGuard> {
        self.try_lock_app(id, mode)?.ok_or_else(|| {
            Error::new(format!(
                "application '{id}' utilisée par une autre opération WCE"
            ))
        })
    }

    pub fn try_lock_runtime(&self, id: &str, mode: LockMode) -> Result<Option<LockGuard>> {
        if !valid_id(id) {
            return Err(Error::new(format!(
                "identifiant de runtime invalide '{id}'"
            )));
        }
        self.try_lock_named(&format!("runtime-{id}"), mode)
    }

    pub fn lock_runtime(&self, id: &str, mode: LockMode) -> Result<LockGuard> {
        self.try_lock_runtime(id, mode)?.ok_or_else(|| {
            Error::new(format!(
                "runtime '{id}' utilisé par une autre opération WCE"
            ))
        })
    }

    pub fn init(&self) -> Result<InitReport> {
        fs::create_dir_all(&self.root).map_err(|error| {
            Error::io(
                format!("création du répertoire de données {}", self.root.display()),
                error,
            )
        })?;
        let root_meta = fs::symlink_metadata(&self.root)
            .map_err(|error| Error::io(format!("inspection de {}", self.root.display()), error))?;
        if !root_meta.file_type().is_dir() {
            return Err(Error::new(format!(
                "{} n'est pas un répertoire",
                self.root.display()
            )));
        }
        for name in [RUNTIMES_DIR, PREFIXES_DIR, APPS_DIR, LOGS_DIR, LOCKS_DIR] {
            let path = self.root.join(name);
            match fs::symlink_metadata(&path) {
                Ok(metadata) => {
                    if !metadata.file_type().is_dir() {
                        return Err(Error::new(format!(
                            "{} existe mais n'est pas un répertoire",
                            path.display()
                        )));
                    }
                }
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                    fs::create_dir(&path).map_err(|error| {
                        Error::io(format!("création de {}", path.display()), error)
                    })?;
                }
                Err(error) => {
                    return Err(Error::io(
                        format!("inspection de {}", path.display()),
                        error,
                    ))
                }
            }
        }
        let _state_lock = self.lock_state(LockMode::Exclusive)?;
        let config_path = self.config_path();
        let created_config = match fs::symlink_metadata(&config_path) {
            Ok(metadata) => {
                if !metadata.file_type().is_file() {
                    return Err(Error::new(format!(
                        "{} existe mais n'est pas un fichier",
                        config_path.display()
                    )));
                }
                let _ = self.load_config()?;
                false
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                self.save_config(&Config::default())?;
                true
            }
            Err(error) => {
                return Err(Error::io(
                    format!("inspection de {}", config_path.display()),
                    error,
                ))
            }
        };
        Ok(InitReport {
            root: self.root.clone(),
            created_config,
        })
    }

    pub fn require_initialized(&self) -> Result<()> {
        let config = self.config_path();
        if !self.root.is_dir() || !config.is_file() {
            return Err(Error::new(format!(
                "répertoire WCE non initialisé ({}): exécuter 'wce init'",
                self.root.display()
            )));
        }
        Ok(())
    }

    pub fn load_config(&self) -> Result<Config> {
        let path = self.config_path();
        let text = fs::read_to_string(&path)
            .map_err(|error| Error::io(format!("lecture de {}", path.display()), error))?;
        let value = Json::parse(&text).map_err(|error| {
            Error::new(format!("{} : JSON invalide : {}", path.display(), error))
        })?;
        Config::from_json(&value)
            .map_err(|error| Error::new(format!("{} : {}", path.display(), error.message())))
    }

    pub fn save_config(&self, config: &Config) -> Result<()> {
        let mut text = config.to_json().to_string_pretty();
        text.push('\n');
        atomic_write(&self.config_path(), text.as_bytes())
    }

    pub fn load_runtime(&self, id: &str) -> Result<Option<RuntimeRecord>> {
        if !valid_id(id) {
            return Err(Error::new(format!(
                "identifiant de runtime invalide '{id}'"
            )));
        }
        let path = self.runtime_record_path(id);
        let metadata = match fs::symlink_metadata(&path) {
            Ok(metadata) => metadata,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(error) => {
                return Err(Error::io(
                    format!("inspection de {}", path.display()),
                    error,
                ))
            }
        };
        if !metadata.file_type().is_file() {
            return Err(Error::new(format!(
                "{} : fichier ordinaire attendu",
                path.display()
            )));
        }
        if metadata.len() > MAX_RECORD_BYTES {
            return Err(Error::new(format!(
                "{} : enregistrement trop volumineux",
                path.display()
            )));
        }
        let text = fs::read_to_string(&path)
            .map_err(|error| Error::io(format!("lecture de {}", path.display()), error))?;
        let value = Json::parse(&text).map_err(|error| {
            Error::new(format!("{} : JSON invalide : {}", path.display(), error))
        })?;
        let record = RuntimeRecord::from_json(&value)
            .map_err(|error| Error::new(format!("{} : {}", path.display(), error.message())))?;
        if record.spec.id != id {
            return Err(Error::new(format!(
                "{} : identifiant '{}' incompatible avec '{}'",
                path.display(),
                record.spec.id,
                id
            )));
        }
        Ok(Some(record))
    }

    pub fn load_app(&self, id: &str) -> Result<Option<AppRecord>> {
        if !valid_id(id) {
            return Err(Error::new(format!(
                "identifiant d'application invalide '{id}'"
            )));
        }
        let path = self.app_path(id);
        let metadata = match fs::symlink_metadata(&path) {
            Ok(metadata) => metadata,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(error) => {
                return Err(Error::io(
                    format!("inspection de {}", path.display()),
                    error,
                ))
            }
        };
        if !metadata.file_type().is_file() {
            return Err(Error::new(format!(
                "{} : fichier ordinaire attendu",
                path.display()
            )));
        }
        let text = fs::read_to_string(&path)
            .map_err(|error| Error::io(format!("lecture de {}", path.display()), error))?;
        let value = Json::parse(&text).map_err(|error| {
            Error::new(format!("{} : JSON invalide : {}", path.display(), error))
        })?;
        let record = AppRecord::from_json(&value)
            .map_err(|error| Error::new(format!("{} : {}", path.display(), error.message())))?;
        if record.id != id {
            return Err(Error::new(format!(
                "{} : identifiant '{}' incompatible avec '{}'",
                path.display(),
                record.id,
                id
            )));
        }
        Ok(Some(record))
    }

    pub fn save_app(&self, record: &AppRecord) -> Result<()> {
        if !valid_id(&record.id) {
            return Err(Error::new(format!(
                "identifiant d'application invalide '{}'",
                record.id
            )));
        }
        let mut text = record.to_json().to_string_pretty();
        text.push('\n');
        atomic_write(&self.app_path(&record.id), text.as_bytes())
    }

    pub fn remove_app_record(&self, id: &str) -> Result<()> {
        if !valid_id(id) {
            return Err(Error::new(format!(
                "identifiant d'application invalide '{id}'"
            )));
        }
        match fs::remove_file(self.app_path(id)) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(Error::io(
                format!("suppression de {}", self.app_path(id).display()),
                error,
            )),
        }
    }

    pub fn list_apps(&self) -> Result<Vec<AppRecord>> {
        let directory = self.apps_dir();
        let entries = fs::read_dir(&directory)
            .map_err(|error| Error::io(format!("lecture de {}", directory.display()), error))?;
        let mut records = Vec::new();
        for entry in entries {
            let entry = entry.map_err(|error| Error::io("parcours des applications", error))?;
            let name = match entry.file_name().into_string() {
                Ok(name) => name,
                Err(_) => continue,
            };
            if name.starts_with('.') || !name.ends_with(".json") {
                continue;
            }
            let id = &name[..name.len() - 5];
            if !valid_id(id) {
                return Err(Error::new(format!(
                    "fichier d'application inattendu dans {} : '{}'",
                    directory.display(),
                    name
                )));
            }
            let Some(record) = self.load_app(id)? else {
                // Enregistrement supprimé concurremment entre le parcours et la lecture.
                continue;
            };
            records.push(record);
        }
        records.sort_by(|left, right| left.id.cmp(&right.id));
        Ok(records)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Config {
    pub selected: BTreeMap<String, String>,
}

impl Config {
    pub fn from_json(value: &Json) -> Result<Self> {
        let object = value
            .as_object()
            .ok_or_else(|| Error::new("configuration : objet JSON attendu"))?;
        for key in object.keys() {
            if key != "schema_version" && key != "selected" {
                return Err(Error::new(format!("configuration : champ inconnu '{key}'")));
            }
        }
        match object.get("schema_version") {
            Some(Json::Int(version)) if *version == RECORD_SCHEMA_VERSION => {}
            Some(_) => return Err(Error::new("configuration : 'schema_version' invalide")),
            None => return Err(Error::new("configuration : 'schema_version' manquant")),
        }
        let selected_value = object
            .get("selected")
            .ok_or_else(|| Error::new("configuration : 'selected' manquant"))?;
        let selected_object = selected_value
            .as_object()
            .ok_or_else(|| Error::new("configuration : 'selected' doit être un objet"))?;
        let mut selected = BTreeMap::new();
        for (kind_value, id_value) in selected_object {
            let kind = RuntimeKind::parse(kind_value)
                .map_err(|error| Error::new(format!("configuration : {}", error.message())))?;
            let id = id_value
                .as_str()
                .ok_or_else(|| Error::new("configuration : identifiant de runtime attendu"))?;
            if !valid_id(id) {
                return Err(Error::new(format!(
                    "configuration : identifiant de runtime invalide '{id}'"
                )));
            }
            selected.insert(kind.as_str().to_string(), id.to_string());
        }
        Ok(Self { selected })
    }

    pub fn to_json(&self) -> Json {
        let mut selected = BTreeMap::new();
        for (kind, id) in &self.selected {
            selected.insert(kind.clone(), Json::Str(id.clone()));
        }
        Json::obj([
            ("schema_version", Json::Int(RECORD_SCHEMA_VERSION)),
            ("selected", Json::Object(selected)),
        ])
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeRecord {
    pub spec: RuntimeSpec,
    pub installed_unix: u64,
}

impl RuntimeRecord {
    pub fn from_json(value: &Json) -> Result<Self> {
        let object = value
            .as_object()
            .ok_or_else(|| Error::new("enregistrement runtime : objet JSON attendu"))?;
        for key in object.keys() {
            if !matches!(key.as_str(), "schema_version" | "installed_unix" | "spec") {
                return Err(Error::new(format!(
                    "enregistrement runtime : champ inconnu '{key}'"
                )));
            }
        }
        match object.get("schema_version") {
            Some(Json::Int(version)) if *version == RECORD_SCHEMA_VERSION => {}
            Some(_) => {
                return Err(Error::new(
                    "enregistrement runtime : 'schema_version' invalide",
                ))
            }
            None => {
                return Err(Error::new(
                    "enregistrement runtime : 'schema_version' manquant",
                ))
            }
        }
        let installed_unix = match object.get("installed_unix") {
            Some(Json::Int(value)) if *value >= 0 => *value as u64,
            Some(_) => {
                return Err(Error::new(
                    "enregistrement runtime : 'installed_unix' invalide",
                ))
            }
            None => {
                return Err(Error::new(
                    "enregistrement runtime : 'installed_unix' manquant",
                ))
            }
        };
        let spec_value = object
            .get("spec")
            .ok_or_else(|| Error::new("enregistrement runtime : 'spec' manquant"))?;
        let spec = RuntimeSpec::from_json(spec_value)?;
        Ok(Self {
            spec,
            installed_unix,
        })
    }

    pub fn to_json(&self) -> Json {
        Json::obj([
            ("schema_version", Json::Int(RECORD_SCHEMA_VERSION)),
            ("installed_unix", Json::Int(self.installed_unix as i64)),
            ("spec", self.spec.to_json()),
        ])
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppState {
    Installing,
    Installed,
    Failed,
}

impl AppState {
    pub fn parse(value: &str) -> Result<Self> {
        match value {
            "installing" => Ok(AppState::Installing),
            "installed" => Ok(AppState::Installed),
            "failed" => Ok(AppState::Failed),
            other => Err(Error::new(format!("état d'application inconnu '{other}'"))),
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            AppState::Installing => "installing",
            AppState::Installed => "installed",
            AppState::Failed => "failed",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstallerInfo {
    pub path: String,
    pub sha256: String,
    pub size: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppRecord {
    pub id: String,
    pub name: String,
    pub state: AppState,
    pub installer: InstallerInfo,
    pub executable: Option<String>,
    pub wine_runtime: String,
    pub allow_experimental: bool,
    pub created_unix: u64,
    pub updated_unix: u64,
    pub last_install_exit_code: Option<i32>,
}

impl AppRecord {
    pub fn prefix_relative(&self) -> String {
        format!("{PREFIXES_DIR}/{}", self.id)
    }

    pub fn from_json(value: &Json) -> Result<Self> {
        let object = value
            .as_object()
            .ok_or_else(|| Error::new("enregistrement application : objet JSON attendu"))?;
        for key in object.keys() {
            if !matches!(
                key.as_str(),
                "schema_version"
                    | "id"
                    | "name"
                    | "state"
                    | "installer"
                    | "executable"
                    | "wine_runtime"
                    | "prefix"
                    | "allow_experimental"
                    | "created_unix"
                    | "updated_unix"
                    | "last_install_exit_code"
            ) {
                return Err(Error::new(format!(
                    "enregistrement application : champ inconnu '{key}'"
                )));
            }
        }
        match object.get("schema_version") {
            Some(Json::Int(version)) if *version == RECORD_SCHEMA_VERSION => {}
            Some(_) => {
                return Err(Error::new(
                    "enregistrement application : 'schema_version' invalide",
                ))
            }
            None => {
                return Err(Error::new(
                    "enregistrement application : 'schema_version' manquant",
                ))
            }
        }
        let id = require_str(object, "id", "enregistrement application")?.to_string();
        if !valid_id(&id) {
            return Err(Error::new(format!(
                "enregistrement application : identifiant invalide '{id}'"
            )));
        }
        let name = require_str(object, "name", "enregistrement application")?.to_string();
        if name.trim().is_empty()
            || name.len() > 128
            || name.chars().any(|character| character.is_control())
        {
            return Err(Error::new("enregistrement application : nom invalide"));
        }
        let state = AppState::parse(require_str(object, "state", "enregistrement application")?)?;
        let installer_value = object
            .get("installer")
            .ok_or_else(|| Error::new("enregistrement application : 'installer' manquant"))?;
        let installer_object = installer_value
            .as_object()
            .ok_or_else(|| Error::new("enregistrement application : 'installer' invalide"))?;
        for key in installer_object.keys() {
            if !matches!(key.as_str(), "path" | "sha256" | "size") {
                return Err(Error::new(format!(
                    "enregistrement application : champ inconnu '{key}' dans 'installer'"
                )));
            }
        }
        let installer_path = require_str(installer_object, "path", "installer")?.to_string();
        if installer_path.is_empty()
            || installer_path.len() > 4096
            || installer_path
                .chars()
                .any(|character| character.is_control())
        {
            return Err(Error::new("installer : chemin invalide"));
        }
        let installer_sha256 = require_str(installer_object, "sha256", "installer")?.to_string();
        if installer_sha256.len() != 64
            || !installer_sha256
                .bytes()
                .all(|byte| byte.is_ascii_hexdigit())
        {
            return Err(Error::new("installer : empreinte SHA-256 invalide"));
        }
        let installer_sha256 = installer_sha256.to_ascii_lowercase();
        let installer_size = match installer_object.get("size") {
            Some(Json::Int(size)) if *size >= 0 => *size as u64,
            Some(_) => return Err(Error::new("installer : 'size' invalide")),
            None => return Err(Error::new("installer : 'size' manquant")),
        };
        let executable = match object.get("executable") {
            None | Some(Json::Null) => None,
            Some(Json::Str(value)) => {
                if value.is_empty()
                    || value.len() > 4096
                    || value.chars().any(|character| character.is_control())
                {
                    return Err(Error::new(
                        "enregistrement application : 'executable' invalide",
                    ));
                }
                Some(value.clone())
            }
            Some(_) => {
                return Err(Error::new(
                    "enregistrement application : 'executable' doit être une chaîne ou null",
                ))
            }
        };
        let wine_runtime =
            require_str(object, "wine_runtime", "enregistrement application")?.to_string();
        if !valid_id(&wine_runtime) {
            return Err(Error::new(
                "enregistrement application : runtime Wine invalide",
            ));
        }
        let prefix = require_str(object, "prefix", "enregistrement application")?;
        if prefix != format!("{PREFIXES_DIR}/{id}") {
            return Err(Error::new(format!(
                "enregistrement application : préfixe inattendu '{prefix}'"
            )));
        }
        let allow_experimental = match object.get("allow_experimental") {
            Some(Json::Bool(value)) => *value,
            Some(_) => {
                return Err(Error::new(
                    "enregistrement application : 'allow_experimental' invalide",
                ))
            }
            None => {
                return Err(Error::new(
                    "enregistrement application : 'allow_experimental' manquant",
                ))
            }
        };
        let created_unix = nonnegative_int(object, "created_unix")?;
        let updated_unix = nonnegative_int(object, "updated_unix")?;
        let last_install_exit_code = match object.get("last_install_exit_code") {
            None | Some(Json::Null) => None,
            Some(Json::Int(code)) => {
                let code = i32::try_from(*code).map_err(|_| {
                    Error::new("enregistrement application : code de sortie invalide")
                })?;
                Some(code)
            }
            Some(_) => {
                return Err(Error::new(
                    "enregistrement application : 'last_install_exit_code' invalide",
                ))
            }
        };
        Ok(Self {
            id,
            name,
            state,
            installer: InstallerInfo {
                path: installer_path,
                sha256: installer_sha256,
                size: installer_size,
            },
            executable,
            wine_runtime,
            allow_experimental,
            created_unix,
            updated_unix,
            last_install_exit_code,
        })
    }

    pub fn to_json(&self) -> Json {
        Json::obj([
            ("schema_version", Json::Int(RECORD_SCHEMA_VERSION)),
            ("id", Json::Str(self.id.clone())),
            ("name", Json::Str(self.name.clone())),
            ("state", Json::Str(self.state.as_str().to_string())),
            (
                "installer",
                Json::obj([
                    ("path", Json::Str(self.installer.path.clone())),
                    ("sha256", Json::Str(self.installer.sha256.clone())),
                    ("size", Json::Int(self.installer.size as i64)),
                ]),
            ),
            (
                "executable",
                self.executable
                    .as_ref()
                    .map_or(Json::Null, |value| Json::Str(value.clone())),
            ),
            ("wine_runtime", Json::Str(self.wine_runtime.clone())),
            ("prefix", Json::Str(self.prefix_relative())),
            ("allow_experimental", Json::Bool(self.allow_experimental)),
            ("created_unix", Json::Int(self.created_unix as i64)),
            ("updated_unix", Json::Int(self.updated_unix as i64)),
            (
                "last_install_exit_code",
                self.last_install_exit_code
                    .map_or(Json::Null, |code| Json::Int(i64::from(code))),
            ),
        ])
    }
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

fn nonnegative_int(object: &BTreeMap<String, Json>, key: &str) -> Result<u64> {
    match object.get(key) {
        Some(Json::Int(value)) if *value >= 0 => Ok(*value as u64),
        Some(_) => Err(Error::new(format!("horodatage invalide '{key}'"))),
        None => Err(Error::new(format!("horodatage requis '{key}' manquant"))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::util::now_unix;

    fn sample_record() -> AppRecord {
        AppRecord {
            id: "7zip".to_string(),
            name: "7-Zip".to_string(),
            state: AppState::Installed,
            installer: InstallerInfo {
                path: "/tmp/7z.exe".to_string(),
                sha256: "a".repeat(64),
                size: 42,
            },
            executable: Some(r"C:\Program Files\7-Zip\7zFM.exe".to_string()),
            wine_runtime: "wine-11.0-test".to_string(),
            allow_experimental: false,
            created_unix: 1,
            updated_unix: 2,
            last_install_exit_code: Some(0),
        }
    }

    #[test]
    fn app_record_roundtrip() {
        let record = sample_record();
        let parsed = AppRecord::from_json(&record.to_json()).unwrap();
        assert_eq!(parsed, record);
    }

    #[test]
    fn app_record_rejects_modified_prefix() {
        let record = sample_record();
        let mut value = record.to_json();
        if let Json::Object(object) = &mut value {
            object.insert(
                "prefix".to_string(),
                Json::Str("prefixes/other".to_string()),
            );
        }
        assert!(AppRecord::from_json(&value).is_err());
    }

    #[test]
    fn config_roundtrip() {
        let mut config = Config::default();
        config
            .selected
            .insert("wine".to_string(), "wine-11.0-test".to_string());
        let parsed = Config::from_json(&config.to_json()).unwrap();
        assert_eq!(parsed, config);
    }

    #[test]
    fn init_creates_layout_and_is_idempotent() {
        let root =
            std::env::temp_dir().join(format!("wce-test-init-{}", crate::util::unique_nonce()));
        let store = Store::new(&root);
        let first = store.init().unwrap();
        assert!(first.created_config);
        let second = store.init().unwrap();
        assert!(!second.created_config);
        assert!(store.runtimes_dir().is_dir());
        assert!(store.prefixes_dir().is_dir());
        assert!(store.apps_dir().is_dir());
        assert!(store.logs_dir().is_dir());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn app_listing_ignores_temporary_files() {
        let root =
            std::env::temp_dir().join(format!("wce-test-apps-{}", crate::util::unique_nonce()));
        let store = Store::new(&root);
        store.init().unwrap();
        store.save_app(&sample_record()).unwrap();
        fs::write(store.apps_dir().join(".temp.tmp"), b"x").unwrap();
        let apps = store.list_apps().unwrap();
        assert_eq!(apps.len(), 1);
        assert_eq!(apps[0].id, "7zip");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn timestamp_is_reasonable() {
        assert!(now_unix() > 1_700_000_000);
    }
}
