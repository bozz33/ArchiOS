//! Installation, lancement et suppression des applications Windows.
//! Chaque application reçoit un préfixe Wine isolé et un enregistrement
//! persistant ; aucun téléchargement de DLL ni exécution hors runtime vérifié.

use crate::error::{Error, Result};
use crate::ids::{suggest_app_id, valid_id};
use crate::json::Json;
use crate::lock::LockMode;
use crate::log::Logger;
use crate::manifest::{Qualification, RuntimeKind};
use crate::runtime;
use crate::sha256::sha256_file;
use crate::store::{AppRecord, AppState, InstallerInfo, Store};
use crate::util::now_unix;
use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus};

const PE_MACHINE_AMD64: u16 = 0x8664;
const MSI_MAGIC: [u8; 8] = [0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstallerProbe {
    pub path: PathBuf,
    pub sha256: String,
    pub size: u64,
}

/// Contrôle le format de l'installateur avant toute exécution :
/// PE x64 (AMD64) uniquement à ce stade, MSI signalé comme non pris en charge.
pub fn inspect_installer(path: &Path) -> Result<InstallerProbe> {
    let metadata = fs::metadata(path).map_err(|error| {
        Error::io(
            format!("inspection de l'installateur {}", path.display()),
            error,
        )
    })?;
    if !metadata.is_file() {
        return Err(Error::new(format!(
            "installateur {} : fichier ordinaire attendu",
            path.display()
        )));
    }
    let size = metadata.len();
    if size < 0x40 {
        return Err(Error::new(format!(
            "installateur {} : fichier trop petit pour être un exécutable Windows",
            path.display()
        )));
    }
    let absolute = std::path::absolute(path)
        .map_err(|error| Error::io(format!("chemin absolu de {}", path.display()), error))?;
    let mut file = File::open(&absolute)
        .map_err(|error| Error::io(format!("ouverture de {}", absolute.display()), error))?;
    let mut header = [0u8; 64];
    file.read_exact(&mut header).map_err(|error| {
        Error::io(
            format!("lecture de l'en-tête de {}", absolute.display()),
            error,
        )
    })?;
    if header[..8] == MSI_MAGIC {
        return Err(Error::new(format!(
            "installateur {} : paquet MSI détecté, non pris en charge par cette version de WCE (prévu en W3)",
            absolute.display()
        )));
    }
    if &header[..2] != b"MZ" {
        return Err(Error::new(format!(
            "installateur {} : en-tête MZ absent (exécutable PE Windows attendu)",
            absolute.display()
        )));
    }
    let pe_offset = u64::from(u32::from_le_bytes([
        header[0x3c],
        header[0x3d],
        header[0x3e],
        header[0x3f],
    ]));
    if !(0x40..=16 * 1024 * 1024).contains(&pe_offset) || pe_offset + 24 > size {
        return Err(Error::new(format!(
            "installateur {} : en-tête PE hors limites",
            absolute.display()
        )));
    }
    file.seek(SeekFrom::Start(pe_offset))
        .map_err(|error| Error::io(format!("déplacement dans {}", absolute.display()), error))?;
    let mut pe_header = [0u8; 24];
    file.read_exact(&mut pe_header).map_err(|error| {
        Error::io(
            format!("lecture de l'en-tête PE de {}", absolute.display()),
            error,
        )
    })?;
    if &pe_header[..4] != b"PE\0\0" {
        return Err(Error::new(format!(
            "installateur {} : signature PE absente",
            absolute.display()
        )));
    }
    let machine = u16::from_le_bytes([pe_header[4], pe_header[5]]);
    if machine != PE_MACHINE_AMD64 {
        let description = match machine {
            0x014c => "x86 (PE32, WoW64 non qualifié dans W1)".to_string(),
            0xaa64 => "ARM64 (hors cible x86-64)".to_string(),
            other => format!("inconnue (0x{other:04x})"),
        };
        return Err(Error::new(format!(
            "installateur {} : architecture {} refusée ; seuls les PE x64 (AMD64) sont acceptés à ce stade",
            absolute.display(),
            description
        )));
    }
    let sha256 = sha256_file(&absolute)
        .map_err(|error| Error::io(format!("empreinte de {}", absolute.display()), error))?;
    Ok(InstallerProbe {
        path: absolute,
        sha256,
        size,
    })
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InstallOptions {
    pub id: Option<String>,
    pub name: Option<String>,
    pub executable: Option<String>,
    pub wine_runtime: Option<String>,
    pub allow_experimental: bool,
    pub reuse_prefix: bool,
    pub installer_args: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RunOptions {
    pub exe: Option<String>,
    pub allow_experimental: bool,
    pub args: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunOutcome {
    pub exit_code: i32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoveOutcome {
    pub id: String,
    pub prefix: PathBuf,
    pub purged: bool,
}

fn validate_executable(executable: &str) -> Result<()> {
    if executable.trim().is_empty()
        || executable.len() > 4096
        || executable.chars().any(|character| character.is_control())
    {
        return Err(Error::new("chemin d'exécutable invalide"));
    }
    Ok(())
}

fn check_prefix_parent(store: &Store) -> Result<()> {
    let directory = store.prefixes_dir();
    let metadata = fs::symlink_metadata(&directory)
        .map_err(|error| Error::io(format!("inspection de {}", directory.display()), error))?;
    if metadata.file_type().is_symlink() || !metadata.file_type().is_dir() {
        return Err(Error::new(format!(
            "{} : répertoire de préfixes invalide",
            directory.display()
        )));
    }
    Ok(())
}

fn validate_name(name: &str) -> Result<()> {
    if name.trim().is_empty()
        || name.len() > 128
        || name.chars().any(|character| character.is_control())
    {
        return Err(Error::new("nom d'application invalide"));
    }
    Ok(())
}

fn exit_code_of(status: &ExitStatus) -> i32 {
    if let Some(code) = status.code() {
        return code;
    }
    #[cfg(unix)]
    {
        use std::os::unix::process::ExitStatusExt;
        if let Some(signal) = status.signal() {
            return 128 + signal;
        }
    }
    1
}

pub fn install(store: &Store, installer: &Path, options: &InstallOptions) -> Result<AppRecord> {
    store.require_initialized()?;
    let probe = inspect_installer(installer)?;
    let id = match &options.id {
        Some(id) => {
            if !valid_id(id) {
                return Err(Error::new(format!(
                    "identifiant d'application invalide '{id}'"
                )));
            }
            id.clone()
        }
        None => suggest_app_id(installer),
    };
    let _app_lock = store.lock_app(&id, LockMode::Exclusive)?;
    if let Some(existing) = store.load_app(&id)? {
        return Err(Error::new(format!(
            "application '{id}' déjà enregistrée (état '{}') ; la supprimer d'abord avec 'wce remove {id}'",
            existing.state.as_str()
        )));
    }
    let name = match &options.name {
        Some(name) => {
            validate_name(name)?;
            name.clone()
        }
        None => installer
            .file_stem()
            .and_then(|value| value.to_str())
            .map(str::to_string)
            .filter(|value| !value.trim().is_empty())
            .unwrap_or_else(|| id.clone()),
    };
    if let Some(executable) = &options.executable {
        validate_executable(executable)?;
    }
    for argument in &options.installer_args {
        if argument.contains('\0') {
            return Err(Error::new("argument d'installateur invalide"));
        }
    }
    let config = store.load_config()?;
    let runtime_id = match &options.wine_runtime {
        Some(id) => id.clone(),
        None => config
            .selected
            .get(RuntimeKind::Wine.as_str())
            .cloned()
            .ok_or_else(|| {
                Error::new(
                    "aucun runtime Wine sélectionné : exécuter 'wce runtime select wine <id>' ou préciser --wine-runtime",
                )
            })?,
    };
    if !valid_id(&runtime_id) {
        return Err(Error::new(format!(
            "identifiant de runtime Wine invalide '{runtime_id}'"
        )));
    }
    let _runtime_lock = store.lock_runtime(&runtime_id, LockMode::Shared)?;
    let runtime_record = store
        .load_runtime(&runtime_id)?
        .ok_or_else(|| Error::new(format!("runtime Wine '{runtime_id}' non installé")))?;
    if runtime_record.spec.kind != RuntimeKind::Wine {
        return Err(Error::new(format!(
            "runtime '{runtime_id}' n'est pas de type 'wine'"
        )));
    }
    if runtime_record.spec.qualification == Qualification::Experimental
        && !options.allow_experimental
    {
        return Err(Error::new(format!(
            "runtime '{runtime_id}' expérimental : installation refusée sans --allow-experimental"
        )));
    }
    runtime::verify_locked(store, &runtime_id).map_err(|error| {
        Error::new(format!(
            "runtime '{runtime_id}' invalide : {}",
            error.message()
        ))
    })?;
    let entrypoint = runtime::entrypoint_path(store, &runtime_record)?;

    check_prefix_parent(store)?;
    let prefix = store.prefix_dir(&id);
    match fs::symlink_metadata(&prefix) {
        Ok(metadata) => {
            if metadata.file_type().is_symlink() || !metadata.file_type().is_dir() {
                return Err(Error::new(format!(
                    "préfixe {} existant mais non répertoire ordinaire",
                    prefix.display()
                )));
            }
            if !options.reuse_prefix {
                return Err(Error::new(format!(
                    "préfixe existant {} : choisir un autre identifiant ou utiliser --reuse-prefix pour réutiliser les données",
                    prefix.display()
                )));
            }
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            fs::create_dir(&prefix).map_err(|error| {
                Error::io(format!("création du préfixe {}", prefix.display()), error)
            })?;
        }
        Err(error) => {
            return Err(Error::io(
                format!("inspection du préfixe {}", prefix.display()),
                error,
            ))
        }
    }

    let installer_path = probe
        .path
        .to_str()
        .ok_or_else(|| Error::new("chemin d'installateur non UTF-8"))?
        .to_string();
    let now = now_unix();
    let mut record = AppRecord {
        id: id.clone(),
        name,
        state: AppState::Installing,
        installer: InstallerInfo {
            path: installer_path,
            sha256: probe.sha256.clone(),
            size: probe.size,
        },
        executable: options.executable.clone(),
        wine_runtime: runtime_id.clone(),
        allow_experimental: options.allow_experimental,
        created_unix: now,
        updated_unix: now,
        last_install_exit_code: None,
    };

    let logger = Logger::new(store);
    logger.record(
        "info",
        "install.start",
        Json::obj([
            ("app", Json::Str(id.clone())),
            ("installer_sha256", Json::Str(probe.sha256.clone())),
            ("runtime", Json::Str(runtime_id.clone())),
            ("reuse_prefix", Json::Bool(options.reuse_prefix)),
            (
                "installer_argc",
                Json::Int(options.installer_args.len() as i64),
            ),
        ]),
    )?;
    store.save_app(&record)?;

    let status = Command::new(&entrypoint)
        .arg(&probe.path)
        .args(&options.installer_args)
        .env("WINEPREFIX", &prefix)
        .env("WINEARCH", "win64")
        .status();

    match status {
        Ok(status) if status.success() => {
            record.state = AppState::Installed;
            record.last_install_exit_code = Some(0);
            record.updated_unix = now_unix();
            store.save_app(&record)?;
            logger.record(
                "info",
                "install.finish",
                Json::obj([("app", Json::Str(id.clone())), ("exit_code", Json::Int(0))]),
            )?;
            Ok(record)
        }
        Ok(status) => {
            let code = status.code();
            record.state = AppState::Failed;
            record.last_install_exit_code = code;
            record.updated_unix = now_unix();
            store.save_app(&record)?;
            logger.record(
                "error",
                "install.failed",
                Json::obj([
                    ("app", Json::Str(id.clone())),
                    (
                        "exit_code",
                        code.map_or(Json::Null, |value| Json::Int(i64::from(value))),
                    ),
                ]),
            )?;
            let description = code
                .map(|value| format!("code {value}"))
                .unwrap_or_else(|| "arrêt par signal".to_string());
            Err(Error::new(format!(
                "installateur terminé avec {} ; préfixe conservé pour diagnostic : {}",
                description,
                prefix.display()
            )))
        }
        Err(error) => {
            record.state = AppState::Failed;
            record.last_install_exit_code = None;
            record.updated_unix = now_unix();
            store.save_app(&record)?;
            let _ = logger.record(
                "error",
                "install.failed",
                Json::obj([
                    ("app", Json::Str(id.clone())),
                    ("exit_code", Json::Null),
                    ("spawn_error", Json::Str(error.to_string())),
                ]),
            );
            Err(Error::new(format!(
                "impossible de lancer Wine ({}) : {}",
                entrypoint.display(),
                error
            )))
        }
    }
}

pub fn run_app(store: &Store, app: &str, options: &RunOptions) -> Result<RunOutcome> {
    store.require_initialized()?;
    if !valid_id(app) {
        return Err(Error::new(format!(
            "identifiant d'application invalide '{app}'"
        )));
    }
    let _app_lock = store.lock_app(app, LockMode::Shared)?;
    let record = store
        .load_app(app)?
        .ok_or_else(|| Error::new(format!("application '{app}' introuvable")))?;
    match record.state {
        AppState::Installed => {}
        AppState::Failed => {
            return Err(Error::new(format!(
                "application '{app}' : dernière installation en échec ; supprimer puis réinstaller"
            )))
        }
        AppState::Installing => {
            return Err(Error::new(format!(
                "application '{app}' : installation interrompue ; supprimer puis réinstaller"
            )))
        }
    }
    let executable = match &options.exe {
        Some(value) => {
            validate_executable(value)?;
            value.clone()
        }
        None => record.executable.clone().ok_or_else(|| {
            Error::new(format!(
                "application '{app}' : aucun exécutable enregistré ; réinstaller avec --executable ou préciser --exe"
            ))
        })?,
    };
    for argument in &options.args {
        if argument.contains('\0') {
            return Err(Error::new("argument de lancement invalide"));
        }
    }
    let _runtime_lock = store.lock_runtime(&record.wine_runtime, LockMode::Shared)?;
    let runtime_record = store.load_runtime(&record.wine_runtime)?.ok_or_else(|| {
        Error::new(format!(
            "runtime Wine '{}' introuvable pour l'application '{app}'",
            record.wine_runtime
        ))
    })?;
    if runtime_record.spec.kind != RuntimeKind::Wine {
        return Err(Error::new(format!(
            "runtime '{}' n'est pas de type 'wine'",
            record.wine_runtime
        )));
    }
    if runtime_record.spec.qualification == Qualification::Experimental
        && !(record.allow_experimental || options.allow_experimental)
    {
        return Err(Error::new(format!(
            "runtime '{}' expérimental : lancer avec --allow-experimental",
            record.wine_runtime
        )));
    }
    runtime::verify_entrypoint(store, &runtime_record)?;
    let entrypoint = runtime::entrypoint_path(store, &runtime_record)?;
    check_prefix_parent(store)?;
    let prefix = store.prefix_dir(app);
    let prefix_metadata = fs::symlink_metadata(&prefix)
        .map_err(|error| Error::io(format!("préfixe {} inaccessible", prefix.display()), error))?;
    if prefix_metadata.file_type().is_symlink() || !prefix_metadata.file_type().is_dir() {
        return Err(Error::new(format!("préfixe {} invalide", prefix.display())));
    }

    let logger = Logger::new(store);
    logger.record(
        "info",
        "run.start",
        Json::obj([
            ("app", Json::Str(app.to_string())),
            ("exe", Json::Str(executable.clone())),
            ("runtime", Json::Str(record.wine_runtime.clone())),
        ]),
    )?;
    match Command::new(&entrypoint)
        .arg(&executable)
        .args(&options.args)
        .env("WINEPREFIX", &prefix)
        .env("WINEARCH", "win64")
        .status()
    {
        Ok(status) => {
            let code = exit_code_of(&status);
            let _ = logger.record(
                "info",
                "run.finish",
                Json::obj([
                    ("app", Json::Str(app.to_string())),
                    ("exit_code", Json::Int(i64::from(code))),
                ]),
            );
            Ok(RunOutcome { exit_code: code })
        }
        Err(error) => {
            let _ = logger.record(
                "error",
                "run.failed",
                Json::obj([
                    ("app", Json::Str(app.to_string())),
                    ("spawn_error", Json::Str(error.to_string())),
                ]),
            );
            Err(Error::new(format!(
                "impossible de lancer Wine ({}) : {}",
                entrypoint.display(),
                error
            )))
        }
    }
}

pub fn remove_app(store: &Store, app: &str, purge: bool) -> Result<RemoveOutcome> {
    store.require_initialized()?;
    if !valid_id(app) {
        return Err(Error::new(format!(
            "identifiant d'application invalide '{app}'"
        )));
    }
    let _app_lock = store.lock_app(app, LockMode::Exclusive)?;
    let _record = store
        .load_app(app)?
        .ok_or_else(|| Error::new(format!("application '{app}' introuvable")))?;
    check_prefix_parent(store)?;
    let prefix = store.prefix_dir(app);
    if purge {
        match fs::symlink_metadata(&prefix) {
            Ok(metadata) => {
                if metadata.file_type().is_symlink() || !metadata.file_type().is_dir() {
                    return Err(Error::new(format!(
                        "refus de purger {} : répertoire ordinaire attendu",
                        prefix.display()
                    )));
                }
                fs::remove_dir_all(&prefix)
                    .map_err(|error| Error::io(format!("purge de {}", prefix.display()), error))?;
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => {
                return Err(Error::io(
                    format!("inspection du préfixe {}", prefix.display()),
                    error,
                ))
            }
        }
    }
    store.remove_app_record(app)?;
    let logger = Logger::new(store);
    logger.record(
        "info",
        "remove",
        Json::obj([
            ("app", Json::Str(app.to_string())),
            ("purged", Json::Bool(purge)),
            ("prefix", Json::Str(prefix.to_string_lossy().to_string())),
        ]),
    )?;
    Ok(RemoveOutcome {
        id: app.to_string(),
        prefix,
        purged: purge,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::util::unique_nonce;

    fn temporary_directory(label: &str) -> PathBuf {
        let directory = std::env::temp_dir().join(format!(
            "wce-test-{}-{}-{}",
            label,
            std::process::id(),
            unique_nonce()
        ));
        fs::create_dir_all(&directory).unwrap();
        directory
    }

    fn fake_pe(machine: u16) -> Vec<u8> {
        let mut bytes = vec![0u8; 0x80];
        bytes[..2].copy_from_slice(b"MZ");
        let offset: u32 = 0x40;
        bytes[0x3c..0x40].copy_from_slice(&offset.to_le_bytes());
        bytes[0x40..0x44].copy_from_slice(b"PE\0\0");
        bytes[0x44..0x46].copy_from_slice(&machine.to_le_bytes());
        bytes
    }

    #[test]
    fn accepts_x64_pe() {
        let directory = temporary_directory("pe");
        let path = directory.join("setup.exe");
        fs::write(&path, fake_pe(PE_MACHINE_AMD64)).unwrap();
        let probe = inspect_installer(&path).unwrap();
        assert_eq!(probe.size, 0x80);
        assert_eq!(probe.sha256.len(), 64);
        let _ = fs::remove_dir_all(&directory);
    }

    #[test]
    fn rejects_other_formats_and_architectures() {
        let directory = temporary_directory("pe-bad");
        let text = directory.join("script.exe");
        fs::write(&text, b"not a PE file at all").unwrap();
        assert!(inspect_installer(&text).is_err());

        let msi = directory.join("setup.msi");
        let mut bytes = vec![0u8; 64];
        bytes[..8].copy_from_slice(&MSI_MAGIC);
        fs::write(&msi, bytes).unwrap();
        assert!(inspect_installer(&msi).is_err());

        let x86 = directory.join("setup32.exe");
        fs::write(&x86, fake_pe(0x014c)).unwrap();
        assert!(inspect_installer(&x86).is_err());

        let _ = fs::remove_dir_all(&directory);
    }
}
