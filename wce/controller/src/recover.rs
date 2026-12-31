//! Récupération après arrêt brutal : nettoyage des staging abandonnés,
//! marquage des installations interrompues et détection des anomalies de
//! préfixes. Aucun préfixe ou contenu inconnu n'est supprimé automatiquement.

use crate::error::{Error, Result};
use crate::json::Json;
use crate::lock::LockMode;
use crate::store::{AppRecord, AppState, Store};
use crate::util::now_unix;
use std::collections::BTreeSet;
use std::fs;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RecoveryReport {
    pub cleaned_staging: Vec<String>,
    pub marked_failed: Vec<String>,
    pub skipped_active: Vec<String>,
    pub missing_prefixes: Vec<String>,
    pub invalid_prefixes: Vec<String>,
    pub orphan_prefixes: Vec<String>,
}

impl RecoveryReport {
    pub fn to_json(&self) -> Json {
        fn strings(values: &[String]) -> Json {
            Json::Array(values.iter().cloned().map(Json::Str).collect())
        }
        Json::obj([
            ("cleaned_staging", strings(&self.cleaned_staging)),
            ("marked_failed", strings(&self.marked_failed)),
            ("skipped_active", strings(&self.skipped_active)),
            ("missing_prefixes", strings(&self.missing_prefixes)),
            ("invalid_prefixes", strings(&self.invalid_prefixes)),
            ("orphan_prefixes", strings(&self.orphan_prefixes)),
        ])
    }

    pub fn is_clean(&self) -> bool {
        self.cleaned_staging.is_empty()
            && self.marked_failed.is_empty()
            && self.skipped_active.is_empty()
            && self.missing_prefixes.is_empty()
            && self.invalid_prefixes.is_empty()
            && self.orphan_prefixes.is_empty()
    }

    pub fn render(&self) -> String {
        if self.is_clean() {
            return "Récupération terminée : aucune anomalie détectée.".to_string();
        }
        let mut lines = Vec::new();
        if !self.cleaned_staging.is_empty() {
            lines.push(format!(
                "Staging abandonné nettoyé : {}",
                self.cleaned_staging.join(", ")
            ));
        }
        if !self.marked_failed.is_empty() {
            lines.push(format!(
                "Installations interrompues marquées en échec : {}",
                self.marked_failed.join(", ")
            ));
        }
        if !self.skipped_active.is_empty() {
            lines.push(format!(
                "Applications actives ignorées : {}",
                self.skipped_active.join(", ")
            ));
        }
        if !self.missing_prefixes.is_empty() {
            lines.push(format!(
                "Préfixes manquants : {}",
                self.missing_prefixes.join(", ")
            ));
        }
        if !self.invalid_prefixes.is_empty() {
            lines.push(format!(
                "Préfixes invalides : {}",
                self.invalid_prefixes.join(", ")
            ));
        }
        if !self.orphan_prefixes.is_empty() {
            lines.push(format!(
                "Préfixes orphelins conservés : {}",
                self.orphan_prefixes.join(", ")
            ));
        }
        lines.join("\n")
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PrefixAnomalies {
    pub missing: Vec<String>,
    pub invalid: Vec<String>,
    pub orphans: Vec<String>,
}

/// Compare les profils enregistrés et le contenu de `prefixes/` sans rien
/// supprimer. Un préfixe orphelin ou un profil sans préfixe est signalé.
pub fn prefix_anomalies(store: &Store, apps: &[AppRecord]) -> Result<PrefixAnomalies> {
    let mut missing = Vec::new();
    let mut invalid = Vec::new();
    let mut orphans = Vec::new();
    let ids: BTreeSet<&str> = apps.iter().map(|app| app.id.as_str()).collect();
    for app in apps {
        let prefix = store.prefix_dir(&app.id);
        match fs::symlink_metadata(&prefix) {
            Ok(metadata) => {
                if metadata.file_type().is_symlink() || !metadata.file_type().is_dir() {
                    invalid.push(app.id.clone());
                }
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                missing.push(app.id.clone())
            }
            Err(error) => {
                return Err(Error::io(
                    format!("inspection du préfixe {}", prefix.display()),
                    error,
                ))
            }
        }
    }
    let directory = store.prefixes_dir();
    let entries = fs::read_dir(&directory)
        .map_err(|error| Error::io(format!("lecture de {}", directory.display()), error))?;
    for entry in entries {
        let entry = entry.map_err(|error| Error::io("parcours des préfixes", error))?;
        let name = entry.file_name().to_string_lossy().to_string();
        if !ids.contains(name.as_str()) {
            orphans.push(name);
        }
    }
    missing.sort();
    invalid.sort();
    orphans.sort();
    Ok(PrefixAnomalies {
        missing,
        invalid,
        orphans,
    })
}

/// Exécute la récupération sûre sous verrou d'état exclusif. Les applications
/// dont le verrou est détenu (installation ou lancement en cours) sont
/// ignorées et listées dans `skipped_active`.
pub fn recover(store: &Store) -> Result<RecoveryReport> {
    store.require_initialized()?;
    let _state_lock = store.lock_state(LockMode::Exclusive)?;
    let mut report = RecoveryReport::default();

    let runtimes_dir = store.runtimes_dir();
    let entries = fs::read_dir(&runtimes_dir)
        .map_err(|error| Error::io(format!("lecture de {}", runtimes_dir.display()), error))?;
    for entry in entries {
        let entry = entry.map_err(|error| Error::io("parcours des runtimes", error))?;
        let name = match entry.file_name().into_string() {
            Ok(name) => name,
            Err(_) => continue,
        };
        if !name.starts_with(".staging-") {
            continue;
        }
        let path = entry.path();
        let metadata = fs::symlink_metadata(&path)
            .map_err(|error| Error::io(format!("inspection de {}", path.display()), error))?;
        if metadata.file_type().is_dir() && !metadata.file_type().is_symlink() {
            fs::remove_dir_all(&path)
                .map_err(|error| Error::io(format!("suppression de {}", path.display()), error))?;
            report.cleaned_staging.push(name);
        }
    }
    report.cleaned_staging.sort();

    let apps = store.list_apps()?;
    for app in &apps {
        match store.try_lock_app(&app.id, LockMode::Exclusive)? {
            Some(_guard) => {
                if app.state == AppState::Installing {
                    let mut updated = app.clone();
                    updated.state = AppState::Failed;
                    updated.last_install_exit_code = None;
                    updated.updated_unix = now_unix();
                    store.save_app(&updated)?;
                    report.marked_failed.push(app.id.clone());
                }
            }
            None => report.skipped_active.push(app.id.clone()),
        }
    }
    report.marked_failed.sort();
    report.skipped_active.sort();

    let anomalies = prefix_anomalies(store, &apps)?;
    report.missing_prefixes = anomalies.missing;
    report.invalid_prefixes = anomalies.invalid;
    report.orphan_prefixes = anomalies.orphans;
    Ok(report)
}
