use serde_json::{Value, json};
use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::Path,
    process::{Command, Output},
};

fn project(root: &Path, devices: &str) -> std::path::PathBuf {
    let path = root.join("project.toml");
    fs::write(&path, format!("schema_version = 1\nauth_dir = 'auth'\n[game]\ntitle = 'sample'\nsource = 'not-built'\nexecutable = 'Game'\narguments = []\nruntime = 'default'\n{devices}")).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
    path
}

fn list(path: &Path, output: Option<&str>) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_yuge-hasi"));
    command
        .args(["devkit", "device", "list", "--project"])
        .arg(path);
    if let Some(output) = output {
        command.args(["--output", output]);
    }
    command.output().unwrap()
}

fn records(output: &Output) -> Vec<Value> {
    assert!(output.stdout.ends_with(b"\n"));
    String::from_utf8(output.stdout.clone())
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect()
}

#[test]
fn device_list_jsonl_preserves_default_and_explicit_json_results() {
    // Both machine modes must expose identical device identities without touching settings.
    let root = tempfile::tempdir().unwrap();
    let path = project(
        root.path(),
        "[devices.deck]\nhost = '192.168.1.2'\nlogin = 'deck'\n",
    );
    let before = fs::read(&path).unwrap();
    let default = list(&path, None);
    let explicit = list(&path, Some("json"));
    assert!(default.status.success(), "{:?}", default);
    assert_eq!(default.stdout, explicit.stdout);
    let output = list(&path, Some("jsonl"));
    assert!(output.status.success());
    assert!(output.stderr.is_empty());
    let events = records(&output);
    assert_eq!(events.len(), 2);
    assert_eq!(
        events[0],
        json!({"protocol_version": 1, "type": "started", "operation": "device_list"})
    );
    assert_eq!(
        events[1],
        json!({"protocol_version": 1, "type": "finished", "status": "succeeded", "result": serde_json::from_slice::<Value>(&default.stdout).unwrap()})
    );
    assert_eq!(fs::read(&path).unwrap(), before);
}

#[test]
fn empty_list_and_invalid_settings_have_distinct_terminal_outcomes() {
    // A failed read must not be mistaken for a successful empty registry.
    let root = tempfile::tempdir().unwrap();
    let path = project(root.path(), "");
    assert_eq!(
        records(&list(&path, Some("jsonl")))[1]["result"],
        json!({"devices": []})
    );
    fs::write(&path, "not valid TOML").unwrap();
    let output = list(&path, Some("jsonl"));
    assert_eq!(output.status.code(), Some(1));
    let events = records(&output);
    assert_eq!(events.len(), 2);
    assert_eq!(events[1]["status"], "failed");
    assert_eq!(events[1]["error"]["code"], "project_error");
    assert!(events[1].get("result").is_none());
    assert!(!output.stderr.is_empty());
    let legacy = list(&path, None);
    assert_eq!(legacy.status.code(), Some(1));
    assert_eq!(
        serde_json::from_slice::<Value>(&legacy.stdout).unwrap()["error"],
        events[1]["error"]
    );
}

#[test]
fn unsupported_jsonl_commands_are_rejected_before_side_effects() {
    // Init would create authentication files if the output-mode guard ran too late.
    let root = tempfile::tempdir().unwrap();
    let config = root.path().join("must-not-exist");
    let output = Command::new(env!("CARGO_BIN_EXE_yuge-hasi"))
        .args(["devkit", "--config"])
        .arg(&config)
        .args(["init", "--output", "jsonl"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(records(&output)[1]["error"]["code"], "invalid_arguments");
    assert!(!config.exists());
}
