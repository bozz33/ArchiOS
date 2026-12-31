//! Interface en ligne de commande `wce`.

use crate::apps::{self, InstallOptions, RunOptions};
use crate::doctor::{self, HostProbe};
use crate::error::{Error, Result};
use crate::json::Json;
use crate::log::Logger;
use crate::manifest::{Manifest, Qualification, RuntimeKind};
use crate::manifest_gen;
use crate::recover;
use crate::runtime;
use crate::store::Store;
use crate::util::atomic_write;
use std::path::{Path, PathBuf};

pub const USAGE: &str = "\
wce — contrôleur WCE pour ArchiOS

Usage :
  wce [--data-dir <répertoire>] <commande> [options]

Commandes :
  init                         Initialise le répertoire de données WCE
  doctor [--json]              Diagnostic hôte, session, runtimes et intégrité
  runtime list [--json]        Liste les runtimes installés
  runtime import <manifeste> [--id <id>] [--files-root <répertoire>] [--json]
                               Importe et vérifie un runtime local
  runtime verify <id> [--json] Vérifie toutes les empreintes d'un runtime
  runtime manifest <répertoire> --id <id> --kind <type> --version <v>
          --license <licence> --source <url> [--source-sha256 <hex>]
          [--qualification <q>] [--entrypoint <chemin>] [--architecture <arch>]
          [--system-lib <nom>]... [--output <manifeste>]
                               Génère un manifeste depuis une arborescence locale
  runtime select <type> <id> [--allow-experimental]
                               Sélectionne wine, dxvk ou vkd3d-proton
  runtime remove <id> [--force]
                               Supprime un runtime installé
  install <installateur.exe> [--id <id>] [--name <nom>] [--executable <chemin Windows>]
          [--wine-runtime <id>] [--allow-experimental] [--reuse-prefix] [--json]
          [-- <arguments de l'installateur>]
  run <application> [--exe <chemin Windows>] [--allow-experimental] [-- <arguments>]
  list [--json]                Liste les applications enregistrées
  remove <application> [--purge] [--json]
  recover [--json]             Nettoie les staging abandonnés, marque les
                               installations interrompues, signale les anomalies
  version                      Affiche la version du contrôleur
  help                         Affiche cette aide

Le répertoire de données peut aussi être défini par WCE_DATA_DIR.
Les runtimes sont importés localement, sans téléchargement ; leurs empreintes
SHA-256 et leur provenance sont vérifiées avant toute utilisation.";

fn print_usage() {
    println!("{USAGE}");
}

fn extract_global(args: &[String]) -> Result<(Option<PathBuf>, Vec<String>)> {
    let mut data_dir: Option<PathBuf> = None;
    let mut output = Vec::new();
    let mut index = 0;
    let mut passthrough = false;
    while index < args.len() {
        let argument = &args[index];
        if passthrough {
            output.push(argument.clone());
            index += 1;
            continue;
        }
        if argument == "--" {
            passthrough = true;
            output.push(argument.clone());
            index += 1;
            continue;
        }
        if argument == "--data-dir" {
            if data_dir.is_some() {
                return Err(Error::usage("--data-dir spécifié plusieurs fois"));
            }
            let value = args
                .get(index + 1)
                .ok_or_else(|| Error::usage("valeur manquante pour --data-dir"))?;
            if value.is_empty() {
                return Err(Error::usage("valeur vide pour --data-dir"));
            }
            data_dir = Some(PathBuf::from(value));
            index += 2;
        } else if let Some(value) = argument.strip_prefix("--data-dir=") {
            if data_dir.is_some() {
                return Err(Error::usage("--data-dir spécifié plusieurs fois"));
            }
            if value.is_empty() {
                return Err(Error::usage("valeur vide pour --data-dir"));
            }
            data_dir = Some(PathBuf::from(value));
            index += 1;
        } else {
            output.push(argument.clone());
            index += 1;
        }
    }
    Ok((data_dir, output))
}

fn take_value(args: &[String], index: &mut usize, flag: &str) -> Result<String> {
    *index += 1;
    let value = args
        .get(*index)
        .ok_or_else(|| Error::usage(format!("valeur manquante pour {flag}")))?;
    if value.is_empty() {
        return Err(Error::usage(format!("valeur vide pour {flag}")));
    }
    Ok(value.clone())
}

fn reject_unknown_option(option: &str, command: &str) -> Error {
    Error::usage(format!(
        "option inconnue pour {command} : '{option}' (voir 'wce help')"
    ))
}

fn path_string(path: &std::path::Path) -> String {
    path.to_string_lossy().to_string()
}

pub fn run(args: &[String]) -> Result<i32> {
    let (data_dir, command_args) = extract_global(args)?;
    let store = match data_dir {
        Some(root) => Store::new(root),
        None => Store::new(Store::default_root()?),
    };
    let command = command_args
        .first()
        .ok_or_else(|| Error::usage("commande requise (voir 'wce help')"))?;
    let rest = &command_args[1..];
    if matches!(rest.first().map(String::as_str), Some("--help" | "-h")) {
        print_usage();
        return Ok(0);
    }
    match command.as_str() {
        "help" | "--help" | "-h" => {
            if !rest.is_empty() {
                return Err(Error::usage("argument inattendu pour help"));
            }
            print_usage();
            Ok(0)
        }
        "version" | "--version" | "-V" => {
            if !rest.is_empty() {
                return Err(Error::usage("argument inattendu pour version"));
            }
            println!("wce {}", env!("CARGO_PKG_VERSION"));
            Ok(0)
        }
        "init" => cmd_init(&store, rest),
        "doctor" => cmd_doctor(&store, rest),
        "runtime" => cmd_runtime(&store, rest),
        "install" => cmd_install(&store, rest),
        "run" => cmd_run(&store, rest),
        "list" => cmd_list(&store, rest),
        "remove" => cmd_remove(&store, rest),
        "recover" => cmd_recover(&store, rest),
        other => Err(Error::usage(format!(
            "commande inconnue '{other}' (voir 'wce help')"
        ))),
    }
}

fn cmd_init(store: &Store, args: &[String]) -> Result<i32> {
    let mut json = false;
    for argument in args {
        match argument.as_str() {
            "--json" => json = true,
            other if other.starts_with('-') => return Err(reject_unknown_option(other, "init")),
            other => {
                return Err(Error::usage(format!(
                    "argument inattendu pour init : '{other}'"
                )))
            }
        }
    }
    let report = store.init()?;
    let logger = Logger::new(store);
    logger.record(
        "info",
        "init",
        Json::obj([
            ("root", Json::Str(path_string(store.root()))),
            ("created_config", Json::Bool(report.created_config)),
        ]),
    )?;
    if json {
        println!(
            "{}",
            Json::obj([
                ("root", Json::Str(path_string(store.root()))),
                ("created_config", Json::Bool(report.created_config)),
            ])
            .to_string_pretty()
        );
    } else if report.created_config {
        println!("Environnement WCE initialisé : {}", store.root().display());
    } else {
        println!(
            "Environnement WCE déjà initialisé : {}",
            store.root().display()
        );
    }
    Ok(0)
}

fn cmd_doctor(store: &Store, args: &[String]) -> Result<i32> {
    let mut json = false;
    for argument in args {
        match argument.as_str() {
            "--json" => json = true,
            other if other.starts_with('-') => return Err(reject_unknown_option(other, "doctor")),
            other => {
                return Err(Error::usage(format!(
                    "argument inattendu pour doctor : '{other}'"
                )))
            }
        }
    }
    let report = doctor::diagnose(store, &HostProbe::detect());
    if json {
        println!("{}", report.to_json().to_string_pretty());
    } else {
        println!("{}", report.render());
    }
    Ok(if report.ok() { 0 } else { 1 })
}

fn cmd_runtime(store: &Store, args: &[String]) -> Result<i32> {
    let subcommand = args.first().ok_or_else(|| {
        Error::usage(
            "sous-commande runtime requise (list, import, verify, manifest, select, remove)",
        )
    })?;
    let rest = &args[1..];
    match subcommand.as_str() {
        "list" => runtime_list(store, rest),
        "import" => runtime_import(store, rest),
        "verify" => runtime_verify(store, rest),
        "manifest" => runtime_manifest(store, rest),
        "select" => runtime_select(store, rest),
        "remove" => runtime_remove(store, rest),
        other => Err(Error::usage(format!(
            "sous-commande runtime inconnue '{other}'"
        ))),
    }
}

fn runtime_list(store: &Store, args: &[String]) -> Result<i32> {
    let mut json = false;
    for argument in args {
        match argument.as_str() {
            "--json" => json = true,
            other if other.starts_with('-') => {
                return Err(reject_unknown_option(other, "runtime list"))
            }
            other => {
                return Err(Error::usage(format!(
                    "argument inattendu pour runtime list : '{other}'"
                )))
            }
        }
    }
    let runtimes = runtime::list(store)?;
    if json {
        let payload = Json::obj([(
            "runtimes",
            Json::Array(runtimes.iter().map(|summary| summary.to_json()).collect()),
        )]);
        println!("{}", payload.to_string_pretty());
    } else if runtimes.is_empty() {
        println!("Aucun runtime installé.");
    } else {
        println!("ID\tTYPE\tVERSION\tQUALIFICATION\tSÉLECTIONNÉ");
        for summary in &runtimes {
            println!(
                "{}\t{}\t{}\t{}\t{}",
                summary.id,
                summary.kind.as_str(),
                summary.version,
                summary.qualification.as_str(),
                summary
                    .selected_for
                    .map_or("-".to_string(), |kind| kind.as_str().to_string())
            );
        }
    }
    Ok(0)
}

fn runtime_import(store: &Store, args: &[String]) -> Result<i32> {
    let mut id: Option<String> = None;
    let mut files_root: Option<PathBuf> = None;
    let mut json = false;
    let mut positional: Vec<String> = Vec::new();
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--id" => id = Some(take_value(args, &mut index, "--id")?),
            "--files-root" => {
                files_root = Some(PathBuf::from(take_value(args, &mut index, "--files-root")?))
            }
            "--json" => json = true,
            other if other.starts_with('-') => {
                return Err(reject_unknown_option(other, "runtime import"))
            }
            other => positional.push(other.to_string()),
        }
        index += 1;
    }
    if positional.len() != 1 {
        return Err(Error::usage(
            "runtime import attend exactement un manifeste JSON",
        ));
    }
    let manifest_path = PathBuf::from(&positional[0]);
    let outcome = runtime::import(store, &manifest_path, id.as_deref(), files_root.as_deref())?;
    let logger = Logger::new(store);
    logger.record(
        "info",
        "runtime.import",
        Json::obj([
            ("id", Json::Str(outcome.id.clone())),
            ("kind", Json::Str(outcome.kind.as_str().to_string())),
            ("files", Json::Int(outcome.files as i64)),
            ("symlinks", Json::Int(outcome.symlinks as i64)),
            ("bytes", Json::Int(outcome.bytes as i64)),
        ]),
    )?;
    if json {
        println!(
            "{}",
            Json::obj([
                ("id", Json::Str(outcome.id.clone())),
                ("kind", Json::Str(outcome.kind.as_str().to_string())),
                ("files", Json::Int(outcome.files as i64)),
                ("symlinks", Json::Int(outcome.symlinks as i64)),
                ("bytes", Json::Int(outcome.bytes as i64)),
                ("verified", Json::Bool(true)),
            ])
            .to_string_pretty()
        );
    } else {
        println!(
            "Runtime '{}' importé et vérifié : {} fichiers, {} liens symboliques, {} octets.",
            outcome.id, outcome.files, outcome.symlinks, outcome.bytes
        );
    }
    Ok(0)
}

fn runtime_manifest(store: &Store, args: &[String]) -> Result<i32> {
    let _ = store;
    let mut id: Option<String> = None;
    let mut kind: Option<String> = None;
    let mut version: Option<String> = None;
    let mut license: Option<String> = None;
    let mut source: Option<String> = None;
    let mut source_sha256: Option<String> = None;
    let mut qualification: Option<String> = None;
    let mut entrypoint: Option<String> = None;
    let mut architecture: Option<String> = None;
    let mut system_dependencies: Vec<String> = Vec::new();
    let mut output: Option<PathBuf> = None;
    let mut json = false;
    let mut positional: Vec<String> = Vec::new();
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--id" => id = Some(take_value(args, &mut index, "--id")?),
            "--kind" => kind = Some(take_value(args, &mut index, "--kind")?),
            "--version" => version = Some(take_value(args, &mut index, "--version")?),
            "--license" => license = Some(take_value(args, &mut index, "--license")?),
            "--source" => source = Some(take_value(args, &mut index, "--source")?),
            "--source-sha256" => {
                source_sha256 = Some(take_value(args, &mut index, "--source-sha256")?)
            }
            "--qualification" => {
                qualification = Some(take_value(args, &mut index, "--qualification")?)
            }
            "--entrypoint" => entrypoint = Some(take_value(args, &mut index, "--entrypoint")?),
            "--architecture" => {
                architecture = Some(take_value(args, &mut index, "--architecture")?)
            }
            "--system-lib" => {
                system_dependencies.push(take_value(args, &mut index, "--system-lib")?)
            }
            "--output" => output = Some(PathBuf::from(take_value(args, &mut index, "--output")?)),
            "--json" => json = true,
            other if other.starts_with('-') => {
                return Err(reject_unknown_option(other, "runtime manifest"))
            }
            other => positional.push(other.to_string()),
        }
        index += 1;
    }
    let _ = json;
    let required = |value: Option<String>, flag: &str| -> Result<String> {
        value.ok_or_else(|| Error::usage(format!("option requise pour runtime manifest : {flag}")))
    };
    let id = required(id, "--id")?;
    let kind = RuntimeKind::parse(&required(kind, "--kind")?)?;
    let version = required(version, "--version")?;
    let license = required(license, "--license")?;
    let source = required(source, "--source")?;
    let qualification = match qualification {
        Some(value) => Qualification::parse(&value)?,
        None => Qualification::Experimental,
    };
    if positional.len() != 1 {
        return Err(Error::usage(
            "runtime manifest attend exactement un répertoire",
        ));
    }
    let options = manifest_gen::GenerateOptions {
        id,
        kind,
        version,
        license,
        source,
        source_sha256,
        qualification,
        entrypoint,
        architecture,
        system_dependencies,
    };
    let spec = manifest_gen::generate_runtime(Path::new(&positional[0]), &options)?;
    let file_count = spec.files.len();
    let manifest = Manifest {
        runtimes: vec![spec],
    };
    let mut text = manifest.to_json().to_string_pretty();
    text.push('\n');
    if let Some(output) = output {
        let parent = output
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));
        if !parent.is_dir() {
            return Err(Error::new(format!(
                "{} : répertoire parent inexistant",
                parent.display()
            )));
        }
        atomic_write(&output, text.as_bytes())?;
        println!(
            "Manifeste écrit : {} ({file_count} entrées).",
            output.display()
        );
    } else {
        print!("{text}");
    }
    Ok(0)
}

fn runtime_verify(store: &Store, args: &[String]) -> Result<i32> {
    let mut json = false;
    let mut positional: Vec<String> = Vec::new();
    for argument in args {
        match argument.as_str() {
            "--json" => json = true,
            other if other.starts_with('-') => {
                return Err(reject_unknown_option(other, "runtime verify"))
            }
            other => positional.push(other.to_string()),
        }
    }
    if positional.len() != 1 {
        return Err(Error::usage(
            "runtime verify attend exactement un identifiant",
        ));
    }
    let report = runtime::verify(store, &positional[0])?;
    let logger = Logger::new(store);
    logger.record(
        "info",
        "runtime.verify",
        Json::obj([
            ("id", Json::Str(report.id.clone())),
            ("files", Json::Int(report.files as i64)),
            ("symlinks", Json::Int(report.symlinks as i64)),
            ("bytes", Json::Int(report.bytes as i64)),
        ]),
    )?;
    if json {
        println!(
            "{}",
            Json::obj([
                ("id", Json::Str(report.id.clone())),
                ("ok", Json::Bool(true)),
                ("files", Json::Int(report.files as i64)),
                ("symlinks", Json::Int(report.symlinks as i64)),
                ("bytes", Json::Int(report.bytes as i64)),
            ])
            .to_string_pretty()
        );
    } else {
        println!(
            "OK : runtime '{}' vérifié ({} fichiers, {} liens symboliques, {} octets).",
            report.id, report.files, report.symlinks, report.bytes
        );
    }
    Ok(0)
}

fn runtime_select(store: &Store, args: &[String]) -> Result<i32> {
    let mut allow_experimental = false;
    let mut positional: Vec<String> = Vec::new();
    for argument in args {
        match argument.as_str() {
            "--allow-experimental" => allow_experimental = true,
            other if other.starts_with('-') => {
                return Err(reject_unknown_option(other, "runtime select"))
            }
            other => positional.push(other.to_string()),
        }
    }
    if positional.len() != 2 {
        return Err(Error::usage(
            "runtime select attend un type (wine, dxvk, vkd3d-proton) et un identifiant",
        ));
    }
    let kind = RuntimeKind::parse(&positional[0])?;
    let id = &positional[1];
    runtime::select(store, kind, id, allow_experimental)?;
    let logger = Logger::new(store);
    logger.record(
        "info",
        "runtime.select",
        Json::obj([
            ("kind", Json::Str(kind.as_str().to_string())),
            ("id", Json::Str(id.clone())),
            ("allow_experimental", Json::Bool(allow_experimental)),
        ]),
    )?;
    println!("Runtime '{}' sélectionné pour '{}'.", id, kind.as_str());
    Ok(0)
}

fn runtime_remove(store: &Store, args: &[String]) -> Result<i32> {
    let mut force = false;
    let mut positional: Vec<String> = Vec::new();
    for argument in args {
        match argument.as_str() {
            "--force" => force = true,
            other if other.starts_with('-') => {
                return Err(reject_unknown_option(other, "runtime remove"))
            }
            other => positional.push(other.to_string()),
        }
    }
    if positional.len() != 1 {
        return Err(Error::usage(
            "runtime remove attend exactement un identifiant",
        ));
    }
    let id = &positional[0];
    let deselected = runtime::remove(store, id, force)?;
    let logger = Logger::new(store);
    logger.record(
        "info",
        "runtime.remove",
        Json::obj([
            ("id", Json::Str(id.clone())),
            ("force", Json::Bool(force)),
            (
                "deselected",
                Json::Array(
                    deselected
                        .iter()
                        .map(|kind| Json::Str(kind.clone()))
                        .collect(),
                ),
            ),
        ]),
    )?;
    if deselected.is_empty() {
        println!("Runtime '{}' supprimé.", id);
    } else {
        println!(
            "Runtime '{}' supprimé (désélectionné pour {}).",
            id,
            deselected.join(", ")
        );
    }
    Ok(0)
}

fn cmd_install(store: &Store, args: &[String]) -> Result<i32> {
    let split = args.iter().position(|argument| argument == "--");
    let (head, tail): (&[String], &[String]) = match split {
        Some(position) => (&args[..position], &args[position + 1..]),
        None => (args, &[]),
    };
    let mut options = InstallOptions {
        installer_args: tail.to_vec(),
        ..InstallOptions::default()
    };
    let mut json = false;
    let mut positional: Vec<String> = Vec::new();
    let mut index = 0;
    while index < head.len() {
        match head[index].as_str() {
            "--id" => options.id = Some(take_value(head, &mut index, "--id")?),
            "--name" => options.name = Some(take_value(head, &mut index, "--name")?),
            "--executable" => {
                options.executable = Some(take_value(head, &mut index, "--executable")?)
            }
            "--wine-runtime" => {
                options.wine_runtime = Some(take_value(head, &mut index, "--wine-runtime")?)
            }
            "--allow-experimental" => options.allow_experimental = true,
            "--reuse-prefix" => options.reuse_prefix = true,
            "--json" => json = true,
            other if other.starts_with('-') => return Err(reject_unknown_option(other, "install")),
            other => positional.push(other.to_string()),
        }
        index += 1;
    }
    if positional.len() != 1 {
        return Err(Error::usage(
            "install attend exactement un chemin d'installateur .exe",
        ));
    }
    let record = apps::install(store, &PathBuf::from(&positional[0]), &options)?;
    if json {
        println!(
            "{}",
            Json::obj([("app", record.to_json())]).to_string_pretty()
        );
    } else {
        println!(
            "Application '{}' ({}) installée.\nPréfixe : {}\nRuntime : {}",
            record.id,
            record.name,
            store.prefix_dir(&record.id).display(),
            record.wine_runtime
        );
    }
    Ok(0)
}

fn cmd_run(store: &Store, args: &[String]) -> Result<i32> {
    let split = args.iter().position(|argument| argument == "--");
    let (head, tail): (&[String], &[String]) = match split {
        Some(position) => (&args[..position], &args[position + 1..]),
        None => (args, &[]),
    };
    let mut options = RunOptions {
        exe: None,
        allow_experimental: false,
        args: tail.to_vec(),
    };
    let mut positional: Vec<String> = Vec::new();
    let mut index = 0;
    while index < head.len() {
        match head[index].as_str() {
            "--exe" => options.exe = Some(take_value(head, &mut index, "--exe")?),
            "--allow-experimental" => options.allow_experimental = true,
            other if other.starts_with('-') => return Err(reject_unknown_option(other, "run")),
            other => positional.push(other.to_string()),
        }
        index += 1;
    }
    if positional.len() != 1 {
        return Err(Error::usage(
            "run attend exactement un identifiant d'application",
        ));
    }
    let outcome = apps::run_app(store, &positional[0], &options)?;
    Ok(outcome.exit_code)
}

fn cmd_list(store: &Store, args: &[String]) -> Result<i32> {
    let mut json = false;
    for argument in args {
        match argument.as_str() {
            "--json" => json = true,
            other if other.starts_with('-') => return Err(reject_unknown_option(other, "list")),
            other => {
                return Err(Error::usage(format!(
                    "argument inattendu pour list : '{other}'"
                )))
            }
        }
    }
    let applications = store.list_apps()?;
    if json {
        println!(
            "{}",
            Json::obj([(
                "apps",
                Json::Array(applications.iter().map(|record| record.to_json()).collect())
            )])
            .to_string_pretty()
        );
    } else if applications.is_empty() {
        println!("Aucune application enregistrée.");
    } else {
        println!("ID\tÉTAT\tNOM\tRUNTIME\tEXÉCUTABLE");
        for record in &applications {
            println!(
                "{}\t{}\t{}\t{}\t{}",
                record.id,
                record.state.as_str(),
                record.name,
                record.wine_runtime,
                record.executable.as_deref().unwrap_or("-")
            );
        }
    }
    Ok(0)
}

fn cmd_remove(store: &Store, args: &[String]) -> Result<i32> {
    let mut purge = false;
    let mut json = false;
    let mut positional: Vec<String> = Vec::new();
    for argument in args {
        match argument.as_str() {
            "--purge" => purge = true,
            "--json" => json = true,
            other if other.starts_with('-') => return Err(reject_unknown_option(other, "remove")),
            other => positional.push(other.to_string()),
        }
    }
    if positional.len() != 1 {
        return Err(Error::usage(
            "remove attend exactement un identifiant d'application",
        ));
    }
    let outcome = apps::remove_app(store, &positional[0], purge)?;
    if json {
        println!(
            "{}",
            Json::obj([
                ("id", Json::Str(outcome.id.clone())),
                ("prefix", Json::Str(path_string(&outcome.prefix))),
                ("purged", Json::Bool(outcome.purged)),
            ])
            .to_string_pretty()
        );
    } else if outcome.purged {
        println!(
            "Application '{}' supprimée et préfixe effacé : {}",
            outcome.id,
            outcome.prefix.display()
        );
    } else {
        println!(
            "Application '{}' retirée de la liste. Préfixe conservé : {}",
            outcome.id,
            outcome.prefix.display()
        );
    }
    Ok(0)
}

fn cmd_recover(store: &Store, args: &[String]) -> Result<i32> {
    let mut json = false;
    for argument in args {
        match argument.as_str() {
            "--json" => json = true,
            other if other.starts_with('-') => return Err(reject_unknown_option(other, "recover")),
            other => {
                return Err(Error::usage(format!(
                    "argument inattendu pour recover : '{other}'"
                )))
            }
        }
    }
    let report = recover::recover(store)?;
    let logger = Logger::new(store);
    logger.record("info", "recover", report.to_json())?;
    if json {
        println!("{}", report.to_json().to_string_pretty());
    } else {
        println!("{}", report.render());
    }
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_global_data_dir_before_passthrough() {
        let args: Vec<String> = [
            "--data-dir",
            "/tmp/wce",
            "run",
            "app",
            "--",
            "--data-dir",
            "passthrough",
        ]
        .iter()
        .map(|value| value.to_string())
        .collect();
        let (data_dir, rest) = extract_global(&args).unwrap();
        assert_eq!(data_dir, Some(PathBuf::from("/tmp/wce")));
        assert_eq!(rest[0], "run");
        assert_eq!(rest.last().unwrap(), "passthrough");
        assert_eq!(rest[2], "--");
    }

    #[test]
    fn rejects_missing_data_dir_value() {
        let args = vec!["--data-dir".to_string()];
        assert!(extract_global(&args).unwrap_err().is_usage());
    }
}
