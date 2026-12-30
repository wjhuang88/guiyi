#![forbid(unsafe_code)]

use guiyi_engine_content::{ProjectManifest, ProjectPath, ProjectStorage};
use serde_json::{json, Value};
use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

fn invoke(root: &Path, call: Value) -> Value {
    let mut child = Command::new(env!("CARGO_BIN_EXE_guiyi-engine-workbench"))
        .arg("--project")
        .arg(root)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    writeln!(child.stdin.take().unwrap(), "{call}").unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}

fn create(root: &Path, id: &str, dry_run: bool) -> Value {
    invoke(
        root,
        json!({
            "id": id,
            "tool": "document.create",
            "input": {
                "id": id,
                "type_id": "example.document",
                "display_name": id
            },
            "dry_run": dry_run
        }),
    )
}

#[test]
fn independent_workbench_processes_preserve_unique_durable_ids_and_preview_is_read_only() {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let root = std::env::temp_dir().join(format!(
        "guiyi-workbench-restart-{}-{nonce}",
        std::process::id()
    ));
    fs::create_dir_all(&root).unwrap();
    let manifest_path = ProjectPath::new("engine-project.json").unwrap();
    let initial = json!({
        "project_id": "project.restart",
        "name": "Restart Test",
        "engine_api_version": "0.1.0",
        "content_schema_version": 1,
        "documents": []
    });
    let storage = ProjectStorage::open(&root).unwrap();
    storage.save_json(&manifest_path, &initial).unwrap();

    let preview = create(&root, "doc.preview", true);
    assert_eq!(preview["status"], "ok");
    assert_eq!(preview["transaction"]["status"], "previewed");
    assert!(storage.audit_records().unwrap().is_empty());
    assert_eq!(storage.load_json::<Value>(&manifest_path).unwrap(), initial);

    let first = create(&root, "doc.first", false);
    let second = create(&root, "doc.second", false);
    assert_eq!(first["transaction"]["status"], "applied");
    assert_eq!(second["transaction"]["status"], "applied");
    assert_ne!(
        first["transaction"]["transaction_id"],
        second["transaction"]["transaction_id"]
    );

    let reopened = ProjectStorage::open(&root).unwrap();
    let manifest: ProjectManifest = reopened.load_json(&manifest_path).unwrap();
    assert_eq!(manifest.documents.len(), 2);
    let audit = reopened.audit_records().unwrap();
    assert_eq!(audit.len(), 2);
    for (record, result) in audit.iter().zip([first, second]) {
        assert_eq!(
            result["transaction"]["transaction_id"],
            record.transaction_id.as_str()
        );
    }
    fs::remove_dir_all(root).unwrap();
}
