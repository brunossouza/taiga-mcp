//! Golden snapshot of every tool signature.
//!
//! This is the contract that must stay stable: renaming a tool, changing a
//! parameter, description or annotation breaks the snapshot. Re-run with
//! `UPDATE_SNAPSHOTS=1 cargo test --test schema` to accept a deliberate change.

use std::collections::BTreeMap;
use std::path::PathBuf;

use serde_json::{Value, json};
use taiga_mcp::TaigaServer;
use taiga_mcp::config::Config;

fn server() -> TaigaServer {
    let map = BTreeMap::from([
        ("TAIGA_URL".to_string(), "https://taiga.invalid".to_string()),
        ("TAIGA_USERNAME".to_string(), "user".to_string()),
        ("TAIGA_PASSWORD".to_string(), "secret".to_string()),
    ]);
    TaigaServer::new(Config::from_map(&map).expect("config")).expect("server")
}

fn snapshot_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/snapshots/tools.json")
}

#[test]
fn tool_signatures_match_golden_snapshot() {
    let server = server();
    let mut tools: Vec<Value> = server
        .tool_router()
        .list_all()
        .into_iter()
        .map(|tool| {
            json!({
                "name": tool.name,
                "description": tool.description,
                "input_schema": tool.input_schema,
                "annotations": tool.annotations,
            })
        })
        .collect();
    tools.sort_by(|left, right| {
        left["name"]
            .as_str()
            .unwrap_or_default()
            .cmp(right["name"].as_str().unwrap_or_default())
    });
    let actual = Value::Array(tools);

    let path = snapshot_path();
    if std::env::var("UPDATE_SNAPSHOTS").is_ok() {
        std::fs::create_dir_all(path.parent().expect("snapshot dir")).expect("create dir");
        let rendered = format!(
            "{}\n",
            serde_json::to_string_pretty(&actual).expect("serialize snapshot")
        );
        std::fs::write(&path, rendered).expect("write snapshot");
        return;
    }

    let raw = std::fs::read_to_string(&path).unwrap_or_else(|error| {
        panic!(
            "missing snapshot at {}: {error}. Generate it with UPDATE_SNAPSHOTS=1 cargo test --test schema",
            path.display()
        )
    });
    let expected: Value = serde_json::from_str(&raw).expect("snapshot is valid JSON");

    if actual != expected {
        let actual_names = tool_names(&actual);
        let expected_names = tool_names(&expected);
        let added: Vec<&String> = actual_names.difference(&expected_names).collect();
        let removed: Vec<&String> = expected_names.difference(&actual_names).collect();
        panic!(
            "tool signatures drifted from tests/snapshots/tools.json\n  added: {added:?}\n  removed: {removed:?}\n\
             If the change is intentional, refresh with UPDATE_SNAPSHOTS=1 cargo test --test schema",
        );
    }
}

fn tool_names(snapshot: &Value) -> std::collections::BTreeSet<String> {
    snapshot
        .as_array()
        .map(|tools| {
            tools
                .iter()
                .filter_map(|tool| tool["name"].as_str().map(ToString::to_string))
                .collect()
        })
        .unwrap_or_default()
}
