use std::collections::BTreeMap;

use taiga_mcp::TaigaServer;
use taiga_mcp::config::{Config, Toolset};
use taiga_mcp::tools::{CORE_TOOLS, EXTRA_TOOLS};

fn config(extra: &[(&str, &str)]) -> Config {
    let mut map = BTreeMap::from([
        (
            "TAIGA_URL".to_string(),
            "https://taiga.example.com".to_string(),
        ),
        ("TAIGA_USERNAME".to_string(), "user".to_string()),
        ("TAIGA_PASSWORD".to_string(), "secret".to_string()),
    ]);
    for (key, value) in extra {
        map.insert((*key).to_string(), (*value).to_string());
    }
    Config::from_map(&map).expect("valid config")
}

fn tool_names(server: &TaigaServer) -> Vec<String> {
    let mut names: Vec<String> = server
        .tool_router()
        .list_all()
        .into_iter()
        .map(|tool| tool.name.to_string())
        .collect();
    names.sort();
    names
}

fn sorted(tools: &[&str]) -> Vec<String> {
    let mut names: Vec<String> = tools.iter().map(ToString::to_string).collect();
    names.sort();
    names
}

#[test]
fn core_parity_set_has_69_tools() {
    assert_eq!(CORE_TOOLS.len(), 69);
}

#[test]
fn full_toolset_exposes_core_plus_extras() {
    let server = TaigaServer::new(config(&[])).unwrap();
    let mut expected = sorted(CORE_TOOLS);
    expected.extend(sorted(EXTRA_TOOLS));
    expected.sort();
    assert_eq!(tool_names(&server), expected);
}

#[test]
fn core_toolset_hides_extras() {
    let server = TaigaServer::new(config(&[("TAIGA_TOOLSET", "core")])).unwrap();
    assert_eq!(tool_names(&server), sorted(CORE_TOOLS));
}

#[test]
fn listed_tool_names_have_no_legacy_prefix() {
    let server = TaigaServer::new(config(&[])).unwrap();
    let names = tool_names(&server);
    assert_eq!(names.len(), CORE_TOOLS.len() + EXTRA_TOOLS.len());
    assert!(names.iter().all(|name| !name.starts_with("taiga_")));
}

#[test]
fn disabled_tools_are_not_listed() {
    let server = TaigaServer::new(config(&[(
        "TAIGA_DISABLED_TOOLS",
        "projects_delete,issues_delete",
    )]))
    .unwrap();
    let names = tool_names(&server);
    assert!(!names.iter().any(|name| name == "projects_delete"));
    assert!(!names.iter().any(|name| name == "issues_delete"));
    assert_eq!(names.len(), CORE_TOOLS.len() + EXTRA_TOOLS.len() - 2);
}

#[test]
fn server_rejects_programmatically_configured_legacy_disabled_tools() {
    let mut config = config(&[]);
    config.disabled_tools.push("taiga_projects_delete".into());
    let error = match TaigaServer::new(config) {
        Ok(_) => panic!("legacy disabled tool name must be rejected"),
        Err(error) => error.to_string(),
    };
    assert!(error.contains("TAIGA_DISABLED_TOOLS"));
    assert!(error.contains("use 'projects_delete'"));
}

#[test]
fn every_tool_has_a_description_and_object_schema() {
    let server = TaigaServer::new(config(&[])).unwrap();
    for tool in server.tool_router().list_all() {
        assert!(
            tool.description.as_deref().is_some_and(|d| !d.is_empty()),
            "{} is missing a description",
            tool.name
        );
        assert_eq!(
            tool.input_schema.get("type").and_then(|v| v.as_str()),
            Some("object"),
            "{} schema is not an object",
            tool.name
        );
    }
}

#[test]
fn representative_annotations_describe_effects_not_policy_guards() {
    let server = TaigaServer::new(config(&[])).unwrap();
    let router = server.tool_router();
    for (name, read_only, destructive, idempotent) in [
        ("projects_list", true, false, true),
        ("projects_create", false, false, false),
        ("projects_update", false, true, false),
        ("history_comment_create", false, false, false),
        ("history_comment_delete", false, true, false),
        ("webhooks_test", false, true, false),
        ("webhooklogs_resend", false, true, false),
        ("project_export", false, false, false),
        ("userstories_attachment_create", false, false, false),
        ("userstories_attachment_delete", false, true, false),
    ] {
        let tool = router.get(name).expect("tool exists");
        let hints = tool.annotations.as_ref().expect("tool annotations");
        assert_eq!(hints.read_only_hint, Some(read_only), "{name}");
        assert_eq!(hints.destructive_hint, Some(destructive), "{name}");
        assert_eq!(hints.idempotent_hint, Some(idempotent), "{name}");
        assert_eq!(hints.open_world_hint, Some(true), "{name}");
    }
}

#[test]
fn tool_names_are_unique() {
    let server = TaigaServer::new(config(&[])).unwrap();
    let tools = server.tool_router().list_all();
    let mut names: Vec<String> = tools.iter().map(|tool| tool.name.to_string()).collect();
    let total = names.len();
    names.sort();
    names.dedup();
    assert_eq!(names.len(), total);
}

#[test]
fn toolset_defaults_to_full() {
    assert_eq!(config(&[]).toolset, Toolset::Full);
}

#[test]
fn update_tools_require_version() {
    let server = TaigaServer::new(config(&[])).unwrap();
    let router = server.tool_router();
    for name in [
        "projects_update",
        "userstories_update",
        "tasks_update",
        "issues_update",
        "epics_update",
        "wiki_update",
    ] {
        let tool = router.get(name).expect("tool exists");
        let required = tool
            .input_schema
            .get("required")
            .and_then(|value| value.as_array())
            .expect("required list");
        assert!(
            required.iter().any(|value| value == "version"),
            "{name} does not require `version`"
        );
    }
}
