use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU64, Ordering};
use wce_controller::json::Json;
use wce_controller::sha256::sha256_hex;

static COUNTER: AtomicU64 = AtomicU64::new(0);

struct Sandbox {
    root: PathBuf,
    data: PathBuf,
    fixtures: PathBuf,
}

impl Sandbox {
    fn new(label: &str) -> Self {
        let root = std::env::temp_dir().join(format!(
            "wce-it-{}-{}-{}-{}",
            label,
            std::process::id(),
            wce_controller::util::unique_nonce(),
            COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
        let data = root.join("data");
        let fixtures = root.join("fixtures");
        fs::create_dir_all(&fixtures).unwrap();
        Self {
            root,
            data,
            fixtures,
        }
    }

    fn wce(&self, args: &[&str]) -> Output {
        self.wce_env(args, &[])
    }

    fn wce_env(&self, args: &[&str], environment: &[(&str, &str)]) -> Output {
        let mut command = Command::new(env!("CARGO_BIN_EXE_wce"));
        command.arg("--data-dir").arg(&self.data).args(args);
        for (key, value) in environment {
            command.env(key, value);
        }
        command.output().expect("exécution de wce")
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).to_string()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).to_string()
}

fn json_stdout(output: &Output) -> Json {
    let text = stdout(output);
    Json::parse(text.trim()).unwrap_or_else(|error| {
        panic!(
            "stdout JSON invalide : {error}\nSTDOUT:\n{text}\nSTDERR:\n{}",
            stderr(output)
        )
    })
}

fn init(sandbox: &Sandbox) {
    let output = sandbox.wce(&["init"]);
    assert!(output.status.success(), "init: {}", stderr(&output));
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

fn write_installer(sandbox: &Sandbox, name: &str) -> PathBuf {
    let path = sandbox.fixtures.join(name);
    fs::write(&path, fake_pe(0x8664)).unwrap();
    path
}

struct RuntimeFixture {
    manifest: PathBuf,
    #[allow(dead_code)]
    files_root: PathBuf,
    #[allow(dead_code)]
    entrypoint: PathBuf,
}

fn runtime_fixture(
    sandbox: &Sandbox,
    id: &str,
    kind: &str,
    version: &str,
    qualification: &str,
    script: &str,
) -> RuntimeFixture {
    let files_root = sandbox.fixtures.join(format!("runtime-src-{id}"));
    let bin = files_root.join("bin");
    fs::create_dir_all(&bin).unwrap();
    let entrypoint = bin.join("wine");
    fs::write(&entrypoint, script).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&entrypoint, fs::Permissions::from_mode(0o755)).unwrap();
    }
    let runtime = Json::obj([
        ("id", Json::Str(id.to_string())),
        ("kind", Json::Str(kind.to_string())),
        ("version", Json::Str(version.to_string())),
        ("license", Json::Str("LGPL-2.1-or-later".to_string())),
        (
            "source",
            Json::Str("https://example.invalid/runtime".to_string()),
        ),
        ("qualification", Json::Str(qualification.to_string())),
        ("entrypoint", Json::Str("bin/wine".to_string())),
        (
            "files",
            Json::Array(vec![Json::obj([
                ("path", Json::Str("bin/wine".to_string())),
                ("sha256", Json::Str(sha256_hex(script.as_bytes()))),
                ("size", Json::Int(script.len() as i64)),
            ])]),
        ),
    ]);
    let manifest_value = Json::obj([
        ("schema_version", Json::Int(1)),
        ("runtimes", Json::Array(vec![runtime])),
    ]);
    let manifest = sandbox.fixtures.join(format!("manifest-{id}.json"));
    fs::write(&manifest, manifest_value.to_string_pretty()).unwrap();
    RuntimeFixture {
        manifest,
        files_root,
        entrypoint,
    }
}

const FAKE_WINE: &str = r#"#!/bin/sh
{
  printf 'WINEPREFIX=%s\n' "$WINEPREFIX"
  printf 'WINEARCH=%s\n' "$WINEARCH"
  for arg in "$@"; do printf 'ARG=%s\n' "$arg"; done
} > "$WCE_FAKE_TRACE"
if [ -n "$WCE_FAKE_STARTED" ]; then printf 'started\n' > "$WCE_FAKE_STARTED"; fi
if [ -n "$WCE_FAKE_RELEASE" ]; then
  while [ ! -f "$WCE_FAKE_RELEASE" ]; do sleep 0.05; done
fi
exit "${WCE_FAKE_EXIT:-0}"
"#;

fn import_runtime(sandbox: &Sandbox, fixture: &RuntimeFixture) -> Output {
    sandbox.wce(&[
        "runtime",
        "import",
        fixture.manifest.to_str().unwrap(),
        "--files-root",
        fixture.files_root.to_str().unwrap(),
        "--json",
    ])
}

#[cfg(unix)]
fn setup_wine(sandbox: &Sandbox, qualification: &str) -> RuntimeFixture {
    let fixture = runtime_fixture(
        sandbox,
        "wine-11.0-test",
        "wine",
        "11.0",
        qualification,
        FAKE_WINE,
    );
    let output = import_runtime(sandbox, &fixture);
    assert!(
        output.status.success(),
        "import runtime: {}",
        stderr(&output)
    );
    let output = sandbox.wce(&[
        "runtime",
        "select",
        "wine",
        "wine-11.0-test",
        "--allow-experimental",
    ]);
    assert!(
        output.status.success(),
        "select runtime: {}",
        stderr(&output)
    );
    fixture
}

fn write_app_record(sandbox: &Sandbox, id: &str, state: &str) {
    let record = Json::obj([
        ("schema_version", Json::Int(1)),
        ("id", Json::Str(id.to_string())),
        ("name", Json::Str(format!("Application {id}"))),
        ("state", Json::Str(state.to_string())),
        (
            "installer",
            Json::obj([
                ("path", Json::Str("/tmp/setup.exe".to_string())),
                ("sha256", Json::Str("a".repeat(64))),
                ("size", Json::Int(1)),
            ]),
        ),
        ("executable", Json::Null),
        ("wine_runtime", Json::Str("wine-11.0-test".to_string())),
        ("prefix", Json::Str(format!("prefixes/{id}"))),
        ("allow_experimental", Json::Bool(false)),
        ("created_unix", Json::Int(1)),
        ("updated_unix", Json::Int(1)),
        ("last_install_exit_code", Json::Null),
    ]);
    fs::write(
        sandbox.data.join("apps").join(format!("{id}.json")),
        record.to_string_pretty(),
    )
    .unwrap();
}

fn check_status(report: &Json, id: &str) -> Option<String> {
    report
        .get("checks")?
        .as_array()?
        .iter()
        .find(|check| check.get("id").and_then(Json::as_str) == Some(id))?
        .get("status")?
        .as_str()
        .map(str::to_string)
}

#[test]
fn init_is_idempotent_and_creates_layout() {
    let sandbox = Sandbox::new("init");
    let first = sandbox.wce(&["init", "--json"]);
    assert!(first.status.success(), "{}", stderr(&first));
    assert_eq!(
        json_stdout(&first)
            .get("created_config")
            .and_then(Json::as_bool),
        Some(true)
    );
    for directory in ["runtimes", "prefixes", "apps", "logs"] {
        assert!(sandbox.data.join(directory).is_dir(), "{directory}");
    }
    assert!(sandbox.data.join("config.json").is_file());
    let second = sandbox.wce(&["init", "--json"]);
    assert!(second.status.success(), "{}", stderr(&second));
    assert_eq!(
        json_stdout(&second)
            .get("created_config")
            .and_then(Json::as_bool),
        Some(false)
    );
}

#[test]
fn runtime_import_verify_select_then_detect_tampering() {
    let sandbox = Sandbox::new("runtime");
    init(&sandbox);
    let fixture = runtime_fixture(
        &sandbox,
        "wine-11.0-test",
        "wine",
        "11.0",
        "qualified",
        FAKE_WINE,
    );
    let output = import_runtime(&sandbox, &fixture);
    assert!(output.status.success(), "{}", stderr(&output));
    let imported = json_stdout(&output);
    assert_eq!(
        imported.get("id").and_then(Json::as_str),
        Some("wine-11.0-test")
    );
    assert_eq!(imported.get("verified").and_then(Json::as_bool), Some(true));
    assert_eq!(imported.get("files").and_then(Json::as_i64), Some(1));

    let output = sandbox.wce(&["runtime", "verify", "wine-11.0-test", "--json"]);
    assert!(output.status.success(), "{}", stderr(&output));
    let verified = json_stdout(&output);
    assert_eq!(verified.get("ok").and_then(Json::as_bool), Some(true));
    assert_eq!(verified.get("files").and_then(Json::as_i64), Some(1));

    let output = sandbox.wce(&["runtime", "select", "wine", "wine-11.0-test"]);
    assert!(output.status.success(), "{}", stderr(&output));
    let output = sandbox.wce(&["runtime", "list", "--json"]);
    assert!(output.status.success(), "{}", stderr(&output));
    let listed = json_stdout(&output);
    let runtimes = listed.get("runtimes").and_then(Json::as_array).unwrap();
    assert_eq!(runtimes.len(), 1);
    assert_eq!(
        runtimes[0].get("selected_for").and_then(Json::as_str),
        Some("wine")
    );

    let output = sandbox.wce(&["doctor", "--json"]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(
        check_status(&json_stdout(&output), "runtime.wine").as_deref(),
        Some("pass")
    );

    let installed = sandbox
        .data
        .join("runtimes")
        .join("wine-11.0-test")
        .join("tree")
        .join("bin")
        .join("wine");
    fs::write(&installed, b"altere").unwrap();
    let output = sandbox.wce(&["runtime", "verify", "wine-11.0-test"]);
    assert!(!output.status.success());
    assert!(
        stderr(&output).contains("divergente"),
        "{}",
        stderr(&output)
    );

    let output = sandbox.wce(&["doctor", "--json"]);
    assert!(!output.status.success());
    let report = json_stdout(&output);
    assert_eq!(
        check_status(&report, "runtime.wine").as_deref(),
        Some("fail")
    );
    assert_eq!(report.get("ok").and_then(Json::as_bool), Some(false));
}

#[test]
fn runtime_remove_requires_force_when_selected() {
    let sandbox = Sandbox::new("runtime-remove");
    init(&sandbox);
    let fixture = runtime_fixture(
        &sandbox,
        "wine-11.0-test",
        "wine",
        "11.0",
        "qualified",
        FAKE_WINE,
    );
    assert!(import_runtime(&sandbox, &fixture).status.success());
    assert!(sandbox
        .wce(&["runtime", "select", "wine", "wine-11.0-test"])
        .status
        .success());
    let output = sandbox.wce(&["runtime", "remove", "wine-11.0-test"]);
    assert!(!output.status.success());
    assert!(stderr(&output).contains("--force"), "{}", stderr(&output));
    let output = sandbox.wce(&["runtime", "remove", "wine-11.0-test", "--force"]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert!(!sandbox
        .data
        .join("runtimes")
        .join("wine-11.0-test")
        .exists());
    let output = sandbox.wce(&["runtime", "list", "--json"]);
    let listed = json_stdout(&output);
    assert!(listed
        .get("runtimes")
        .and_then(Json::as_array)
        .unwrap()
        .is_empty());
}

#[test]
fn import_rejects_traversal_and_bad_digest_without_leaving_staging() {
    let sandbox = Sandbox::new("import-errors");
    init(&sandbox);

    let traversal_manifest = Json::obj([
        ("id", Json::Str("wine-bad".to_string())),
        ("kind", Json::Str("wine".to_string())),
        ("version", Json::Str("11.0".to_string())),
        ("license", Json::Str("LGPL-2.1-or-later".to_string())),
        (
            "source",
            Json::Str("https://example.invalid/runtime".to_string()),
        ),
        ("qualification", Json::Str("qualified".to_string())),
        ("entrypoint", Json::Str("../evil".to_string())),
        (
            "files",
            Json::Array(vec![Json::obj([
                ("path", Json::Str("../evil".to_string())),
                ("sha256", Json::Str("a".repeat(64))),
                ("size", Json::Int(1)),
            ])]),
        ),
    ]);
    let manifest = sandbox.fixtures.join("traversal.json");
    fs::write(
        &manifest,
        Json::obj([
            ("schema_version", Json::Int(1)),
            ("runtimes", Json::Array(vec![traversal_manifest])),
        ])
        .to_string_pretty(),
    )
    .unwrap();
    let output = sandbox.wce(&["runtime", "import", manifest.to_str().unwrap()]);
    assert!(!output.status.success());
    assert!(stderr(&output).contains("interdit"), "{}", stderr(&output));

    let files_root = sandbox.fixtures.join("bad-digest-src");
    fs::create_dir_all(files_root.join("bin")).unwrap();
    fs::write(files_root.join("bin").join("wine"), b"binaire").unwrap();
    let bad_runtime = Json::obj([
        ("id", Json::Str("wine-bad".to_string())),
        ("kind", Json::Str("wine".to_string())),
        ("version", Json::Str("11.0".to_string())),
        ("license", Json::Str("LGPL-2.1-or-later".to_string())),
        (
            "source",
            Json::Str("https://example.invalid/runtime".to_string()),
        ),
        ("qualification", Json::Str("qualified".to_string())),
        ("entrypoint", Json::Str("bin/wine".to_string())),
        (
            "files",
            Json::Array(vec![Json::obj([
                ("path", Json::Str("bin/wine".to_string())),
                ("sha256", Json::Str("0".repeat(64))),
                ("size", Json::Int(7)),
            ])]),
        ),
    ]);
    let manifest = sandbox.fixtures.join("bad-digest.json");
    fs::write(
        &manifest,
        Json::obj([
            ("schema_version", Json::Int(1)),
            ("runtimes", Json::Array(vec![bad_runtime])),
        ])
        .to_string_pretty(),
    )
    .unwrap();
    let output = sandbox.wce(&[
        "runtime",
        "import",
        manifest.to_str().unwrap(),
        "--files-root",
        files_root.to_str().unwrap(),
    ]);
    assert!(!output.status.success());
    assert!(
        stderr(&output).contains("empreinte SHA-256 divergente"),
        "{}",
        stderr(&output)
    );
    let entries: Vec<_> = fs::read_dir(sandbox.data.join("runtimes"))
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect();
    assert!(entries.is_empty(), "staging résiduel : {entries:?}");
}

#[test]
fn experimental_runtime_requires_explicit_flag() {
    let sandbox = Sandbox::new("experimental");
    init(&sandbox);
    let fixture = runtime_fixture(
        &sandbox,
        "wine-exp",
        "wine",
        "12.0-rc3",
        "experimental",
        FAKE_WINE,
    );
    let output = import_runtime(&sandbox, &fixture);
    assert!(output.status.success(), "{}", stderr(&output));
    let output = sandbox.wce(&["runtime", "select", "wine", "wine-exp"]);
    assert!(!output.status.success());
    assert!(
        stderr(&output).contains("expérimental"),
        "{}",
        stderr(&output)
    );
    let output = sandbox.wce(&[
        "runtime",
        "select",
        "wine",
        "wine-exp",
        "--allow-experimental",
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    let output = sandbox.wce(&["doctor", "--json"]);
    assert!(output.status.success(), "{}", stderr(&output));
    let report = json_stdout(&output);
    assert_eq!(
        check_status(&report, "runtime.wine").as_deref(),
        Some("warn")
    );
}

#[test]
fn doctor_reports_uninitialized_and_missing_runtime() {
    let sandbox = Sandbox::new("doctor");
    let output = sandbox.wce(&["doctor", "--json"]);
    assert!(!output.status.success());
    let report = json_stdout(&output);
    assert_eq!(
        check_status(&report, "home.layout").as_deref(),
        Some("fail")
    );
    assert_eq!(report.get("ok").and_then(Json::as_bool), Some(false));

    init(&sandbox);
    let output = sandbox.wce(&["doctor", "--json"]);
    assert!(!output.status.success());
    let report = json_stdout(&output);
    assert_eq!(
        check_status(&report, "home.layout").as_deref(),
        Some("pass")
    );
    assert_eq!(
        check_status(&report, "runtime.wine").as_deref(),
        Some("fail")
    );
}

#[test]
fn installer_validation_happens_before_any_record() {
    let sandbox = Sandbox::new("installer-validation");
    init(&sandbox);
    let text_installer = sandbox.fixtures.join("notes.exe");
    fs::write(&text_installer, vec![b'x'; 128]).unwrap();
    let output = sandbox.wce(&["install", text_installer.to_str().unwrap()]);
    assert!(!output.status.success());
    assert!(stderr(&output).contains("MZ"), "{}", stderr(&output));

    let x86_installer = sandbox.fixtures.join("setup32.exe");
    fs::write(&x86_installer, fake_pe(0x014c)).unwrap();
    let output = sandbox.wce(&["install", x86_installer.to_str().unwrap()]);
    assert!(!output.status.success());
    assert!(stderr(&output).contains("x86"), "{}", stderr(&output));

    let output = sandbox.wce(&["list", "--json"]);
    let listed = json_stdout(&output);
    assert!(listed
        .get("apps")
        .and_then(Json::as_array)
        .unwrap()
        .is_empty());
    assert_eq!(
        fs::read_dir(sandbox.data.join("prefixes")).unwrap().count(),
        0
    );
}

#[test]
fn install_requires_selected_wine_runtime() {
    let sandbox = Sandbox::new("no-runtime");
    init(&sandbox);
    let installer = write_installer(&sandbox, "setup.exe");
    let output = sandbox.wce(&["install", installer.to_str().unwrap()]);
    assert!(!output.status.success());
    assert!(
        stderr(&output).contains("aucun runtime Wine sélectionné"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn install_rejects_invalid_application_id() {
    let sandbox = Sandbox::new("bad-id");
    init(&sandbox);
    let installer = write_installer(&sandbox, "setup.exe");
    let output = sandbox.wce(&["install", installer.to_str().unwrap(), "--id", "../evil"]);
    assert!(!output.status.success());
    assert!(
        stderr(&output).contains("identifiant"),
        "{}",
        stderr(&output)
    );
}

#[cfg(unix)]
#[test]
fn install_run_list_remove_end_to_end() {
    let sandbox = Sandbox::new("install");
    init(&sandbox);
    let _fixture = setup_wine(&sandbox, "qualified");
    let installer = write_installer(&sandbox, "7z2602-x64.exe");
    let prefix = sandbox.data.join("prefixes").join("7zip");
    let trace = sandbox.root.join("trace-install.txt");
    let output = sandbox.wce_env(
        &[
            "install",
            installer.to_str().unwrap(),
            "--id",
            "7zip",
            "--name",
            "7-Zip",
            "--executable",
            r"C:\Program Files\7-Zip\7zFM.exe",
            "--json",
            "--",
            "/S",
        ],
        &[("WCE_FAKE_TRACE", trace.to_str().unwrap())],
    );
    assert!(output.status.success(), "{}", stderr(&output));
    let installed = json_stdout(&output);
    assert_eq!(
        installed
            .get("app")
            .unwrap()
            .get("state")
            .and_then(Json::as_str),
        Some("installed")
    );
    assert!(prefix.is_dir());
    let trace_text = fs::read_to_string(&trace).unwrap();
    assert!(trace_text.contains(&format!("WINEPREFIX={}", prefix.display())));
    assert!(trace_text.contains("WINEARCH=win64"));
    assert!(trace_text.contains(&format!("ARG={}", installer.display())));
    assert!(trace_text.contains("ARG=/S"));

    let output = sandbox.wce_env(
        &["install", installer.to_str().unwrap(), "--id", "7zip"],
        &[("WCE_FAKE_TRACE", trace.to_str().unwrap())],
    );
    assert!(!output.status.success());
    assert!(
        stderr(&output).contains("déjà enregistrée"),
        "{}",
        stderr(&output)
    );

    let output = sandbox.wce(&["list", "--json"]);
    let listed = json_stdout(&output);
    let apps = listed.get("apps").and_then(Json::as_array).unwrap();
    assert_eq!(apps.len(), 1);
    assert_eq!(apps[0].get("id").and_then(Json::as_str), Some("7zip"));
    assert_eq!(
        apps[0].get("executable").and_then(Json::as_str),
        Some(r"C:\Program Files\7-Zip\7zFM.exe")
    );

    let trace_run = sandbox.root.join("trace-run.txt");
    let output = sandbox.wce_env(
        &["run", "7zip", "--", "--version", "arg with space"],
        &[
            ("WCE_FAKE_TRACE", trace_run.to_str().unwrap()),
            ("WCE_FAKE_EXIT", "7"),
        ],
    );
    assert_eq!(output.status.code(), Some(7), "stderr: {}", stderr(&output));
    let run_text = fs::read_to_string(&trace_run).unwrap();
    assert!(run_text.contains(r"ARG=C:\Program Files\7-Zip\7zFM.exe"));
    assert!(run_text.contains("ARG=--version"));
    assert!(run_text.contains("ARG=arg with space"));
    assert!(run_text.contains("WINEARCH=win64"));

    let log_text = fs::read_to_string(sandbox.data.join("logs").join("wce.jsonl")).unwrap();
    let events: Vec<Json> = log_text
        .lines()
        .map(|line| Json::parse(line).expect("ligne JSONL valide"))
        .collect();
    for expected in [
        "init",
        "runtime.import",
        "runtime.select",
        "install.start",
        "install.finish",
        "run.start",
        "run.finish",
    ] {
        assert!(
            events
                .iter()
                .any(|event| event.get("event").and_then(Json::as_str) == Some(expected)),
            "événement manquant : {expected}"
        );
    }

    let output = sandbox.wce(&["remove", "7zip", "--json"]);
    assert!(output.status.success(), "{}", stderr(&output));
    let removed = json_stdout(&output);
    assert_eq!(removed.get("purged").and_then(Json::as_bool), Some(false));
    assert!(prefix.is_dir());
    let output = sandbox.wce(&["list", "--json"]);
    assert!(json_stdout(&output)
        .get("apps")
        .and_then(Json::as_array)
        .unwrap()
        .is_empty());

    let output = sandbox.wce_env(
        &["install", installer.to_str().unwrap(), "--id", "7zip"],
        &[("WCE_FAKE_TRACE", trace.to_str().unwrap())],
    );
    assert!(!output.status.success());
    assert!(
        stderr(&output).contains("--reuse-prefix"),
        "{}",
        stderr(&output)
    );

    let output = sandbox.wce_env(
        &[
            "install",
            installer.to_str().unwrap(),
            "--id",
            "7zip",
            "--reuse-prefix",
        ],
        &[("WCE_FAKE_TRACE", trace.to_str().unwrap())],
    );
    assert!(output.status.success(), "{}", stderr(&output));

    let output = sandbox.wce(&["remove", "7zip", "--purge", "--json"]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(
        json_stdout(&output).get("purged").and_then(Json::as_bool),
        Some(true)
    );
    assert!(!prefix.exists());
}

#[cfg(unix)]
#[test]
fn failed_installer_is_recorded_and_cannot_run() {
    let sandbox = Sandbox::new("failed-install");
    init(&sandbox);
    let _fixture = setup_wine(&sandbox, "qualified");
    let installer = write_installer(&sandbox, "broken.exe");
    let trace = sandbox.root.join("trace.txt");
    let output = sandbox.wce_env(
        &["install", installer.to_str().unwrap(), "--id", "broken"],
        &[
            ("WCE_FAKE_TRACE", trace.to_str().unwrap()),
            ("WCE_FAKE_EXIT", "3"),
        ],
    );
    assert!(!output.status.success());
    assert!(stderr(&output).contains("code 3"), "{}", stderr(&output));
    assert!(sandbox.data.join("prefixes").join("broken").is_dir());

    let output = sandbox.wce(&["list", "--json"]);
    let listed = json_stdout(&output);
    let app = &listed.get("apps").and_then(Json::as_array).unwrap()[0];
    assert_eq!(app.get("state").and_then(Json::as_str), Some("failed"));
    assert_eq!(
        app.get("last_install_exit_code").and_then(Json::as_i64),
        Some(3)
    );

    let output = sandbox.wce_env(
        &["run", "broken"],
        &[("WCE_FAKE_TRACE", trace.to_str().unwrap())],
    );
    assert!(!output.status.success());
    assert!(stderr(&output).contains("échec"), "{}", stderr(&output));

    let output = sandbox.wce(&["remove", "broken", "--purge"]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert!(!sandbox.data.join("prefixes").join("broken").exists());
}

#[cfg(unix)]
#[test]
fn experimental_install_requires_flag() {
    let sandbox = Sandbox::new("experimental-install");
    init(&sandbox);
    let _fixture = setup_wine(&sandbox, "experimental");
    let installer = write_installer(&sandbox, "setup.exe");
    let trace = sandbox.root.join("trace.txt");
    let output = sandbox.wce_env(
        &["install", installer.to_str().unwrap(), "--id", "demo"],
        &[("WCE_FAKE_TRACE", trace.to_str().unwrap())],
    );
    assert!(!output.status.success());
    assert!(
        stderr(&output).contains("expérimental"),
        "{}",
        stderr(&output)
    );
    let output = sandbox.wce_env(
        &[
            "install",
            installer.to_str().unwrap(),
            "--id",
            "demo",
            "--allow-experimental",
        ],
        &[("WCE_FAKE_TRACE", trace.to_str().unwrap())],
    );
    assert!(output.status.success(), "{}", stderr(&output));
}

#[cfg(unix)]
#[test]
fn run_refuses_tampered_entrypoint() {
    let sandbox = Sandbox::new("tamper-run");
    init(&sandbox);
    let _fixture = setup_wine(&sandbox, "qualified");
    let installer = write_installer(&sandbox, "setup.exe");
    let trace = sandbox.root.join("trace.txt");
    let output = sandbox.wce_env(
        &["install", installer.to_str().unwrap(), "--id", "demo"],
        &[("WCE_FAKE_TRACE", trace.to_str().unwrap())],
    );
    assert!(output.status.success(), "{}", stderr(&output));

    let installed_entrypoint = sandbox
        .data
        .join("runtimes")
        .join("wine-11.0-test")
        .join("tree")
        .join("bin")
        .join("wine");
    fs::write(&installed_entrypoint, b"#!/bin/sh\nexit 0\n").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&installed_entrypoint, fs::Permissions::from_mode(0o755)).unwrap();
    }
    let tampered_trace = sandbox.root.join("trace-tamper.txt");
    let output = sandbox.wce_env(
        &["run", "demo", "--exe", r"C:\app.exe"],
        &[("WCE_FAKE_TRACE", tampered_trace.to_str().unwrap())],
    );
    assert!(!output.status.success());
    assert!(
        stderr(&output).contains("divergente"),
        "{}",
        stderr(&output)
    );
    assert!(
        !tampered_trace.exists(),
        "le runtime altéré ne doit pas être exécuté"
    );
}

#[test]
fn recover_cleans_staging_and_reports_prefix_anomalies() {
    let sandbox = Sandbox::new("recover");
    init(&sandbox);

    let staging = sandbox.data.join("runtimes").join(".staging-wine-stale");
    fs::create_dir_all(staging.join("tree").join("bin")).unwrap();
    fs::write(staging.join("tree").join("bin").join("wine"), b"partiel").unwrap();

    let interrupted_prefix = sandbox.data.join("prefixes").join("interrupted");
    fs::create_dir_all(&interrupted_prefix).unwrap();
    fs::write(interrupted_prefix.join("donnees.txt"), b"a conserver").unwrap();
    write_app_record(&sandbox, "interrupted", "installing");
    write_app_record(&sandbox, "missing", "installed");

    let orphan_prefix = sandbox.data.join("prefixes").join("orphan");
    fs::create_dir_all(&orphan_prefix).unwrap();
    fs::write(orphan_prefix.join("donnees.txt"), b"inconnu").unwrap();

    let output = sandbox.wce(&["recover", "--json"]);
    assert!(output.status.success(), "{}", stderr(&output));
    let report = json_stdout(&output);
    let list = |key: &str| -> Vec<String> {
        report
            .get(key)
            .and_then(Json::as_array)
            .unwrap()
            .iter()
            .map(|value| value.as_str().unwrap().to_string())
            .collect()
    };
    assert_eq!(list("cleaned_staging"), vec![".staging-wine-stale"]);
    assert_eq!(list("marked_failed"), vec!["interrupted"]);
    assert!(list("skipped_active").is_empty());
    assert_eq!(list("missing_prefixes"), vec!["missing"]);
    assert_eq!(list("orphan_prefixes"), vec!["orphan"]);
    assert!(list("invalid_prefixes").is_empty());

    assert!(!staging.exists());
    assert!(interrupted_prefix.is_dir());
    assert!(orphan_prefix.is_dir());
    assert_eq!(
        fs::read(orphan_prefix.join("donnees.txt")).unwrap(),
        b"inconnu"
    );

    let output = sandbox.wce(&["list", "--json"]);
    let listed = json_stdout(&output);
    let apps = listed.get("apps").and_then(Json::as_array).unwrap();
    let interrupted = apps
        .iter()
        .find(|app| app.get("id").and_then(Json::as_str) == Some("interrupted"))
        .unwrap();
    assert_eq!(
        interrupted.get("state").and_then(Json::as_str),
        Some("failed")
    );

    let output = sandbox.wce(&["doctor", "--json"]);
    assert!(!output.status.success());
    let report = json_stdout(&output);
    assert_eq!(
        check_status(&report, "apps.profiles").as_deref(),
        Some("fail")
    );

    let output = sandbox.wce(&["recover", "--json"]);
    assert!(output.status.success(), "{}", stderr(&output));
    let report = json_stdout(&output);
    assert!(report
        .get("cleaned_staging")
        .and_then(Json::as_array)
        .unwrap()
        .is_empty());
    assert!(report
        .get("marked_failed")
        .and_then(Json::as_array)
        .unwrap()
        .is_empty());
    assert_eq!(
        report
            .get("orphan_prefixes")
            .and_then(Json::as_array)
            .unwrap()
            .len(),
        1
    );

    let log_text = fs::read_to_string(sandbox.data.join("logs").join("wce.jsonl")).unwrap();
    assert!(log_text.lines().any(|line| {
        let event = Json::parse(line).unwrap();
        event.get("event").and_then(Json::as_str) == Some("recover")
    }));
}

#[test]
fn runtime_manifest_generates_imports_and_verifies_tree() {
    let sandbox = Sandbox::new("manifest-gen");
    init(&sandbox);
    let tree = sandbox.fixtures.join("wine-runtime-tree");
    fs::create_dir_all(tree.join("bin")).unwrap();
    fs::create_dir_all(tree.join("lib").join("wine")).unwrap();
    let entrypoint = tree.join("bin").join("wine");
    fs::write(&entrypoint, FAKE_WINE).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&entrypoint, fs::Permissions::from_mode(0o755)).unwrap();
        std::os::unix::fs::symlink("data.bin", tree.join("lib").join("wine").join("link.bin"))
            .unwrap();
    }
    fs::write(tree.join("lib").join("wine").join("data.bin"), b"donnees").unwrap();

    let manifest = sandbox.fixtures.join("generated-manifest.json");
    let source_sha = "a".repeat(64);
    let output = sandbox.wce(&[
        "runtime",
        "manifest",
        tree.to_str().unwrap(),
        "--id",
        "wine-tree-test",
        "--kind",
        "wine",
        "--version",
        "11.0",
        "--license",
        "LGPL-2.1-or-later",
        "--source",
        "https://example.invalid/wine-11.0.tar.xz",
        "--source-sha256",
        &source_sha,
        "--qualification",
        "qualified",
        "--entrypoint",
        "bin/wine",
        "--architecture",
        "x86_64",
        "--system-lib",
        "libc.so.6",
        "--system-lib",
        "libX11.so.6",
        "--output",
        manifest.to_str().unwrap(),
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    let parsed = Json::parse(&fs::read_to_string(&manifest).unwrap()).unwrap();
    assert_eq!(parsed.get("schema_version").and_then(Json::as_i64), Some(2));
    let spec = &parsed.get("runtimes").and_then(Json::as_array).unwrap()[0];
    assert_eq!(
        spec.get("architecture").and_then(Json::as_str),
        Some("x86_64")
    );
    assert_eq!(
        spec.get("source_sha256").and_then(Json::as_str),
        Some(source_sha.as_str())
    );
    assert_eq!(
        spec.get("system_dependencies")
            .and_then(Json::as_array)
            .unwrap()
            .len(),
        2
    );

    let output = sandbox.wce(&[
        "runtime",
        "import",
        manifest.to_str().unwrap(),
        "--files-root",
        tree.to_str().unwrap(),
        "--json",
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    let imported = json_stdout(&output);
    assert_eq!(imported.get("files").and_then(Json::as_i64), Some(2));
    #[cfg(unix)]
    assert_eq!(imported.get("symlinks").and_then(Json::as_i64), Some(1));

    #[cfg(unix)]
    let installed_tree = sandbox
        .data
        .join("runtimes")
        .join("wine-tree-test")
        .join("tree");
    #[cfg(unix)]
    let installed_entrypoint = installed_tree.join("bin").join("wine");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = fs::metadata(&installed_entrypoint)
            .unwrap()
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(mode, 0o755);
    }

    let output = sandbox.wce(&["runtime", "verify", "wine-tree-test", "--json"]);
    assert!(output.status.success(), "{}", stderr(&output));
    let verified = json_stdout(&output);
    assert_eq!(verified.get("files").and_then(Json::as_i64), Some(2));
    #[cfg(unix)]
    assert_eq!(verified.get("symlinks").and_then(Json::as_i64), Some(1));

    let output = sandbox.wce(&["runtime", "select", "wine", "wine-tree-test"]);
    assert!(output.status.success(), "{}", stderr(&output));
    let output = sandbox.wce(&["doctor", "--json"]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(
        check_status(&json_stdout(&output), "runtime.wine").as_deref(),
        Some("pass")
    );

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&installed_entrypoint, fs::Permissions::from_mode(0o644)).unwrap();
        let output = sandbox.wce(&["runtime", "verify", "wine-tree-test"]);
        assert!(!output.status.success());
        assert!(stderr(&output).contains("mode"), "{}", stderr(&output));
        fs::set_permissions(&installed_entrypoint, fs::Permissions::from_mode(0o755)).unwrap();
        let link = installed_tree.join("lib").join("wine").join("link.bin");
        fs::remove_file(&link).unwrap();
        std::os::unix::fs::symlink("../../bin/wine", &link).unwrap();
        let output = sandbox.wce(&["runtime", "verify", "wine-tree-test"]);
        assert!(!output.status.success());
        assert!(
            stderr(&output).contains("cible du lien"),
            "{}",
            stderr(&output)
        );
    }
}

#[cfg(unix)]
struct RunningWine {
    child: std::process::Child,
    release: PathBuf,
}

#[cfg(unix)]
impl RunningWine {
    fn spawn(sandbox: &Sandbox, tag: &str) -> Self {
        let started = sandbox.root.join(format!("started-{tag}.txt"));
        let release = sandbox.root.join(format!("release-{tag}.txt"));
        let trace = sandbox.root.join(format!("trace-run-{tag}.txt"));
        let _ = fs::remove_file(&started);
        let _ = fs::remove_file(&release);
        let mut child = Command::new(env!("CARGO_BIN_EXE_wce"))
            .arg("--data-dir")
            .arg(&sandbox.data)
            .args(["run", "demo", "--exe", r"C:\Program Files\Demo\demo.exe"])
            .env("WCE_FAKE_TRACE", &trace)
            .env("WCE_FAKE_STARTED", &started)
            .env("WCE_FAKE_RELEASE", &release)
            .spawn()
            .expect("lancement de wce run");
        let mut attempts = 0;
        while !started.exists() {
            attempts += 1;
            assert!(
                attempts < 200,
                "le faux Wine n'a pas démarré (code {:?})",
                child.try_wait()
            );
            std::thread::sleep(std::time::Duration::from_millis(25));
        }
        Self { child, release }
    }

    fn release(&mut self) -> std::process::ExitStatus {
        let _ = fs::write(&self.release, b"go");
        self.child.wait().expect("attente de wce run")
    }
}

#[cfg(unix)]
impl Drop for RunningWine {
    fn drop(&mut self) {
        let _ = fs::write(&self.release, b"go");
        let _ = self.child.wait();
    }
}

#[cfg(unix)]
#[test]
fn active_run_blocks_remove_purge_and_runtime_removal() {
    let sandbox = Sandbox::new("active-run");
    init(&sandbox);
    let _fixture = setup_wine(&sandbox, "qualified");
    let installer = write_installer(&sandbox, "demo.exe");
    let trace = sandbox.root.join("trace-install.txt");
    let output = sandbox.wce_env(
        &["install", installer.to_str().unwrap(), "--id", "demo"],
        &[("WCE_FAKE_TRACE", trace.to_str().unwrap())],
    );
    assert!(output.status.success(), "{}", stderr(&output));
    let prefix = sandbox.data.join("prefixes").join("demo");

    let mut first = RunningWine::spawn(&sandbox, "first");
    let mut second = RunningWine::spawn(&sandbox, "second");

    let output = sandbox.wce(&["remove", "demo", "--purge"]);
    assert!(!output.status.success());
    assert!(
        stderr(&output).contains("utilisée") || stderr(&output).contains("verrou"),
        "{}",
        stderr(&output)
    );
    assert!(prefix.is_dir());

    let output = sandbox.wce(&["remove", "demo"]);
    assert!(!output.status.success());
    assert!(stderr(&output).contains("utilisée"), "{}", stderr(&output));

    let output = sandbox.wce(&["runtime", "remove", "wine-11.0-test", "--force"]);
    assert!(!output.status.success());
    assert!(stderr(&output).contains("utilisé"), "{}", stderr(&output));
    assert!(sandbox
        .data
        .join("runtimes")
        .join("wine-11.0-test")
        .is_dir());

    let output = sandbox.wce(&["recover", "--json"]);
    assert!(output.status.success(), "{}", stderr(&output));
    let report = json_stdout(&output);
    let skipped = report
        .get("skipped_active")
        .and_then(Json::as_array)
        .unwrap();
    assert_eq!(skipped.len(), 1);
    assert_eq!(skipped[0].as_str(), Some("demo"));
    assert!(report
        .get("marked_failed")
        .and_then(Json::as_array)
        .unwrap()
        .is_empty());

    assert!(first.release().success());
    assert!(second.release().success());

    let output = sandbox.wce(&["remove", "demo", "--purge"]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert!(!prefix.exists());

    let output = sandbox.wce(&["runtime", "remove", "wine-11.0-test", "--force"]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert!(!sandbox
        .data
        .join("runtimes")
        .join("wine-11.0-test")
        .exists());
}
