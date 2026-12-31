//! Diagnostic `wce doctor` : hôte, session, état du magasin et intégrité des
//! runtimes sélectionnés. Aucun contrôle ne modifie le système.

use crate::error::{Error, Result};
use crate::json::Json;
use crate::manifest::{Qualification, RuntimeKind};
use crate::recover::prefix_anomalies;
use crate::runtime;
use crate::store::{AppState, Config, Store};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostProbe {
    pub arch: String,
    pub os_name: Option<String>,
    pub os_id: Option<String>,
    pub variant_id: Option<String>,
    pub kernel: Option<String>,
    pub session_type: Option<String>,
    pub wayland_display: Option<bool>,
    pub display: Option<bool>,
    pub ntsync: bool,
}

impl HostProbe {
    pub fn detect() -> Self {
        let mut os_release = BTreeMap::new();
        if let Ok(text) = fs::read_to_string("/etc/os-release") {
            os_release = parse_os_release(&text);
        }
        let kernel = fs::read_to_string("/proc/sys/kernel/osrelease")
            .ok()
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty());
        Self {
            arch: std::env::consts::ARCH.to_string(),
            os_name: os_release
                .get("PRETTY_NAME")
                .cloned()
                .or_else(|| os_release.get("NAME").cloned()),
            os_id: os_release.get("ID").cloned(),
            variant_id: os_release.get("VARIANT_ID").cloned(),
            kernel,
            session_type: nonempty_env("XDG_SESSION_TYPE"),
            wayland_display: nonempty_env("WAYLAND_DISPLAY").map(|_| true),
            display: nonempty_env("DISPLAY").map(|_| true),
            ntsync: Path::new("/dev/ntsync").exists(),
        }
    }
}

fn nonempty_env(name: &str) -> Option<String> {
    std::env::var(name)
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

fn parse_os_release(text: &str) -> BTreeMap<String, String> {
    let mut values = BTreeMap::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some((key, raw)) = line.split_once('=') {
            let raw = raw.trim();
            let unquoted = if raw.len() >= 2
                && ((raw.starts_with('"') && raw.ends_with('"'))
                    || (raw.starts_with('\'') && raw.ends_with('\'')))
            {
                &raw[1..raw.len() - 1]
            } else {
                raw
            };
            let value = unquoted
                .replace("\\\"", "\"")
                .replace("\\'", "'")
                .replace("\\\\", "\\");
            values.insert(key.trim().to_string(), value);
        }
    }
    values
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckStatus {
    Pass,
    Warn,
    Fail,
}

impl CheckStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            CheckStatus::Pass => "PASS",
            CheckStatus::Warn => "WARN",
            CheckStatus::Fail => "FAIL",
        }
    }

    pub fn as_json(self) -> &'static str {
        match self {
            CheckStatus::Pass => "pass",
            CheckStatus::Warn => "warn",
            CheckStatus::Fail => "fail",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Check {
    pub id: String,
    pub status: CheckStatus,
    pub detail: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    pub checks: Vec<Check>,
    pub pass: usize,
    pub warn: usize,
    pub fail: usize,
}

impl Report {
    pub fn new(checks: Vec<Check>) -> Self {
        let pass = checks
            .iter()
            .filter(|check| check.status == CheckStatus::Pass)
            .count();
        let warn = checks
            .iter()
            .filter(|check| check.status == CheckStatus::Warn)
            .count();
        let fail = checks
            .iter()
            .filter(|check| check.status == CheckStatus::Fail)
            .count();
        Self {
            checks,
            pass,
            warn,
            fail,
        }
    }

    pub fn ok(&self) -> bool {
        self.fail == 0
    }

    pub fn to_json(&self) -> Json {
        Json::obj([
            (
                "checks",
                Json::Array(
                    self.checks
                        .iter()
                        .map(|check| {
                            Json::obj([
                                ("id", Json::Str(check.id.clone())),
                                ("status", Json::Str(check.status.as_json().to_string())),
                                ("detail", Json::Str(check.detail.clone())),
                            ])
                        })
                        .collect(),
                ),
            ),
            (
                "summary",
                Json::obj([
                    ("pass", Json::Int(self.pass as i64)),
                    ("warn", Json::Int(self.warn as i64)),
                    ("fail", Json::Int(self.fail as i64)),
                ]),
            ),
            ("ok", Json::Bool(self.ok())),
        ])
    }

    pub fn render(&self) -> String {
        let mut lines = Vec::new();
        for check in &self.checks {
            lines.push(format!(
                "[{}] {:<22} {}",
                check.status.as_str(),
                check.id,
                check.detail
            ));
        }
        lines.push(format!(
            "Résumé : {} PASS, {} WARN, {} FAIL",
            self.pass, self.warn, self.fail
        ));
        lines.join("\n")
    }
}

fn check(id: &str, status: CheckStatus, detail: impl Into<String>) -> Check {
    Check {
        id: id.to_string(),
        status,
        detail: detail.into(),
    }
}

pub fn diagnose(store: &Store, probe: &HostProbe) -> Report {
    let mut checks = Vec::new();

    let arch_status = if probe.arch == "x86_64" {
        CheckStatus::Pass
    } else {
        CheckStatus::Warn
    };
    checks.push(check(
        "host.arch",
        arch_status,
        format!(
            "{} (cible principale x86-64 ; ARM64 est expérimental)",
            probe.arch
        ),
    ));

    let os_check = match (
        probe.os_id.as_deref(),
        probe.variant_id.as_deref(),
        probe.os_name.as_deref(),
    ) {
        (Some("fedora"), Some(variant), name) if variant.eq_ignore_ascii_case("kinoite") => check(
            "host.os",
            CheckStatus::Pass,
            format!(
                "{} (Fedora Kinoite, référence S0/S1)",
                name.unwrap_or("Fedora")
            ),
        ),
        (Some("fedora"), _, name) => check(
            "host.os",
            CheckStatus::Warn,
            format!(
                "{} : Fedora sans variante Kinoite détectée",
                name.unwrap_or("Fedora")
            ),
        ),
        (Some(id), _, name) => check(
            "host.os",
            CheckStatus::Warn,
            format!(
                "{} (id={}) : base non qualifiée pour S0/S1 (référence : Fedora Kinoite 45)",
                name.unwrap_or(id),
                id
            ),
        ),
        (None, _, Some(name)) => check(
            "host.os",
            CheckStatus::Warn,
            format!("{name} : système hors référence Linux Fedora Kinoite"),
        ),
        (None, _, None) => check(
            "host.os",
            CheckStatus::Warn,
            "système non identifié (/etc/os-release absent) : environnement de développement ou hôte non Linux",
        ),
    };
    checks.push(os_check);

    match &probe.kernel {
        Some(kernel) => checks.push(check(
            "host.kernel",
            CheckStatus::Pass,
            format!("noyau Linux {kernel}"),
        )),
        None => checks.push(check(
            "host.kernel",
            CheckStatus::Warn,
            "version de noyau indisponible (/proc/sys/kernel/osrelease absent)",
        )),
    }

    let session = match (probe.session_type.as_deref(), probe.wayland_display) {
        (Some(session), Some(true)) if session.eq_ignore_ascii_case("wayland") => check(
            "host.session",
            CheckStatus::Pass,
            "session Wayland (XDG_SESSION_TYPE=wayland, WAYLAND_DISPLAY défini)",
        ),
        (Some(session), _) if session.eq_ignore_ascii_case("x11") => check(
            "host.session",
            CheckStatus::Warn,
            "session X11 : Wayland/XWayland non détecté",
        ),
        (_, Some(true)) => check(
            "host.session",
            CheckStatus::Pass,
            "Wayland détecté (WAYLAND_DISPLAY défini)",
        ),
        (Some(session), _) => check(
            "host.session",
            CheckStatus::Warn,
            format!("session '{session}' sans WAYLAND_DISPLAY"),
        ),
        (None, _) => check(
            "host.session",
            CheckStatus::Warn,
            "aucune session graphique Wayland détectée (variables XDG_SESSION_TYPE/WAYLAND_DISPLAY absentes)",
        ),
    };
    checks.push(session);

    checks.push(check(
        "host.ntsync",
        if probe.ntsync {
            CheckStatus::Pass
        } else {
            CheckStatus::Warn
        },
        if probe.ntsync {
            "/dev/ntsync présent (NTSYNC toujours soumis à qualification séparée)"
        } else {
            "/dev/ntsync absent (optionnel ; repli WineServer)"
        },
    ));

    let config_result: Result<Config> = if store.config_path().is_file() && store.root().is_dir() {
        store
            .require_initialized()
            .and_then(|_| store.load_config())
    } else {
        Err(Error::new(format!(
            "répertoire WCE non initialisé ({}): exécuter 'wce init'",
            store.root().display()
        )))
    };
    match config_result {
        Ok(config) => {
            let missing: Vec<&str> = [
                ("runtimes", store.runtimes_dir()),
                ("prefixes", store.prefixes_dir()),
                ("apps", store.apps_dir()),
                ("logs", store.logs_dir()),
                ("locks", store.locks_dir()),
            ]
            .into_iter()
            .filter_map(|(name, path)| if path.is_dir() { None } else { Some(name) })
            .collect();
            if missing.is_empty() {
                checks.push(check(
                    "home.layout",
                    CheckStatus::Pass,
                    format!("{} (configuration valide)", store.root().display()),
                ));
            } else {
                checks.push(check(
                    "home.layout",
                    CheckStatus::Fail,
                    format!(
                        "{} : répertoires manquants ({})",
                        store.root().display(),
                        missing.join(", ")
                    ),
                ));
            }
            runtime_checks(store, &config, &mut checks);
            app_checks(store, &mut checks);
        }
        Err(error) => {
            checks.push(check("home.layout", CheckStatus::Fail, error.message()));
        }
    }

    Report::new(checks)
}

fn app_checks(store: &Store, checks: &mut Vec<Check>) {
    let apps = match store.list_apps() {
        Ok(apps) => apps,
        Err(error) => {
            checks.push(check("apps.profiles", CheckStatus::Fail, error.message()));
            return;
        }
    };
    let anomalies = match prefix_anomalies(store, &apps) {
        Ok(anomalies) => anomalies,
        Err(error) => {
            checks.push(check("apps.profiles", CheckStatus::Fail, error.message()));
            return;
        }
    };
    let mut warnings: Vec<String> = Vec::new();
    let mut failures: Vec<String> = Vec::new();
    for app in &apps {
        match app.state {
            AppState::Installed => {}
            AppState::Installing => warnings.push(format!(
                "{} : installation interrompue (wce recover)",
                app.id
            )),
            AppState::Failed => warnings.push(format!("{} : installation en échec", app.id)),
        }
        if anomalies.missing.contains(&app.id) {
            let message = format!("{} : préfixe manquant", app.id);
            if app.state == AppState::Installed {
                failures.push(message);
            } else {
                warnings.push(message);
            }
        }
        if anomalies.invalid.contains(&app.id) {
            failures.push(format!("{} : préfixe invalide", app.id));
        }
    }
    for orphan in &anomalies.orphans {
        warnings.push(format!("{orphan} : préfixe orphelin"));
    }
    if !failures.is_empty() {
        failures.extend(warnings);
        checks.push(check(
            "apps.profiles",
            CheckStatus::Fail,
            failures.join("; "),
        ));
    } else if !warnings.is_empty() {
        checks.push(check(
            "apps.profiles",
            CheckStatus::Warn,
            warnings.join("; "),
        ));
    } else {
        checks.push(check(
            "apps.profiles",
            CheckStatus::Pass,
            format!("{} application(s), préfixes cohérents", apps.len()),
        ));
    }
}

fn runtime_checks(store: &Store, config: &Config, checks: &mut Vec<Check>) {
    for kind in RuntimeKind::ALL {
        let check_id = format!("runtime.{}", kind.as_str());
        match config.selected.get(kind.as_str()) {
            None => {
                if kind == RuntimeKind::Wine {
                    checks.push(check(
                        &check_id,
                        CheckStatus::Fail,
                        "aucun runtime Wine sélectionné : importer puis exécuter 'wce runtime select wine <id>'",
                    ));
                } else {
                    checks.push(check(
                        &check_id,
                        CheckStatus::Warn,
                        "non sélectionné (optionnel pour W1)",
                    ));
                }
            }
            Some(id) => match runtime::verify(store, id) {
                Err(error) => checks.push(check(
                    &check_id,
                    CheckStatus::Fail,
                    format!("runtime '{id}' invalide : {}", error.message()),
                )),
                Ok(report) => {
                    let record = match store.load_runtime(id) {
                        Ok(Some(record)) => record,
                        Ok(None) => {
                            checks.push(check(
                                &check_id,
                                CheckStatus::Fail,
                                format!("runtime '{id}' introuvable"),
                            ));
                            continue;
                        }
                        Err(error) => {
                            checks.push(check(&check_id, CheckStatus::Fail, error.message()));
                            continue;
                        }
                    };
                    if record.spec.kind != kind {
                        checks.push(check(
                            &check_id,
                            CheckStatus::Fail,
                            format!(
                                "runtime '{id}' de type '{}' sélectionné pour '{}'",
                                record.spec.kind.as_str(),
                                kind.as_str()
                            ),
                        ));
                    } else if record.spec.qualification == Qualification::Experimental {
                        checks.push(check(
                            &check_id,
                            CheckStatus::Warn,
                            format!(
                                "runtime '{id}' expérimental ({} fichiers vérifiés)",
                                report.files
                            ),
                        ));
                    } else {
                        checks.push(check(
                            &check_id,
                            CheckStatus::Pass,
                            format!(
                                "runtime '{id}' vérifié ({} fichiers, {} octets)",
                                report.files, report.bytes
                            ),
                        ));
                    }
                }
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_os_release() {
        let values = parse_os_release(
            "NAME=\"Fedora Linux\"\nVARIANT_ID=kinoite\nPRETTY_NAME=\"Fedora Linux 45 (Kinoite)\"\n# comment\n",
        );
        assert_eq!(values.get("VARIANT_ID").unwrap(), "kinoite");
        assert_eq!(
            values.get("PRETTY_NAME").unwrap(),
            "Fedora Linux 45 (Kinoite)"
        );
    }

    #[test]
    fn report_summary_and_exit_condition() {
        let report = Report::new(vec![
            check("a", CheckStatus::Pass, "ok"),
            check("b", CheckStatus::Warn, "attention"),
            check("c", CheckStatus::Fail, "ko"),
        ]);
        assert!(!report.ok());
        assert_eq!((report.pass, report.warn, report.fail), (1, 1, 1));
        assert!(Report::new(vec![check("a", CheckStatus::Pass, "ok")]).ok());
    }
}
