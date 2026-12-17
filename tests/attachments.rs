use std::collections::BTreeMap;
use std::path::PathBuf;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::CallToolResult;
use serde_json::json;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

use taiga_mcp::TaigaServer;
use taiga_mcp::config::Config;
use taiga_mcp::mcp::params::{AttachmentCreateParams, AttachmentUpdateParams, IdParams};

fn config(base_url: &str, extra: &[(&str, &str)]) -> Config {
    let mut map = BTreeMap::from([
        ("TAIGA_URL".to_string(), base_url.to_string()),
        ("TAIGA_USERNAME".to_string(), "user".to_string()),
        ("TAIGA_PASSWORD".to_string(), "secret".to_string()),
    ]);
    for (key, value) in extra {
        map.insert((*key).to_string(), (*value).to_string());
    }
    Config::from_map(&map).expect("valid config")
}

async fn fixture(extra: &[(&str, &str)]) -> (MockServer, TaigaServer) {
    let mock = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/v1/auth"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "auth_token": "token",
            "refresh": "refresh"
        })))
        .mount(&mock)
        .await;
    let server = TaigaServer::new(config(&mock.uri(), extra)).expect("server");
    (mock, server)
}

fn text(result: &CallToolResult) -> String {
    result
        .content
        .first()
        .and_then(|content| content.as_text())
        .map(|text| text.text.clone())
        .unwrap_or_default()
}

fn base64_params() -> AttachmentCreateParams {
    AttachmentCreateParams {
        project: 1,
        object_id: 2,
        file_path: None,
        content_base64: Some(STANDARD.encode(b"hello taiga")),
        filename: Some("note.txt".to_string()),
        description: Some("from integration test".to_string()),
        is_deprecated: None,
        from_comment: None,
        content_type: None,
    }
}

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("taiga-mcp-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[tokio::test]
async fn uploads_base64_attachment() {
    let (mock, server) = fixture(&[]).await;
    Mock::given(method("POST"))
        .and(path("/api/v1/userstories/attachments"))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({"id": 99})))
        .mount(&mock)
        .await;

    let result = server
        .userstories_attachment_create(Parameters(base64_params()))
        .await;
    assert_ne!(result.is_error, Some(true), "{}", text(&result));
    assert!(text(&result).contains("99"));
}

#[tokio::test]
async fn rejects_missing_content_source() {
    let (_mock, server) = fixture(&[]).await;
    let mut params = base64_params();
    params.content_base64 = None;
    let result = server
        .userstories_attachment_create(Parameters(params))
        .await;
    assert_eq!(result.is_error, Some(true));
    assert!(text(&result).contains("file_path` or `content_base64"));
}

#[tokio::test]
async fn rejects_ambiguous_content_source() {
    let (_mock, server) = fixture(&[]).await;
    let mut params = base64_params();
    params.file_path = Some("/tmp/whatever".to_string());
    let result = server.tasks_attachment_create(Parameters(params)).await;
    assert_eq!(result.is_error, Some(true));
    assert!(text(&result).contains("only one"));
}

#[tokio::test]
async fn rejects_files_outside_allowed_dirs() {
    let allowed = temp_dir("allow");
    let outside = temp_dir("outside");
    let secret = outside.join("secret.txt");
    std::fs::write(&secret, b"do not upload").unwrap();

    let (_mock, server) =
        fixture(&[("TAIGA_ALLOWED_UPLOAD_DIRS", allowed.to_str().unwrap())]).await;
    let mut params = base64_params();
    params.content_base64 = None;
    params.file_path = Some(secret.to_str().unwrap().to_string());
    params.filename = None;

    let result = server.tasks_attachment_create(Parameters(params)).await;
    assert_eq!(result.is_error, Some(true));
    assert!(text(&result).contains("outside TAIGA_ALLOWED_UPLOAD_DIRS"));
}

#[tokio::test]
async fn uploads_file_from_allowed_dir() {
    let allowed = temp_dir("allow-ok");
    let file = allowed.join("report.md");
    std::fs::write(&file, b"# report").unwrap();

    let (mock, server) = fixture(&[("TAIGA_ALLOWED_UPLOAD_DIRS", allowed.to_str().unwrap())]).await;
    Mock::given(method("POST"))
        .and(path("/api/v1/issues/attachments"))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({"id": 7})))
        .mount(&mock)
        .await;

    let mut params = base64_params();
    params.content_base64 = None;
    params.file_path = Some(file.to_str().unwrap().to_string());
    params.filename = None;

    let result = server.issues_attachment_create(Parameters(params)).await;
    assert_ne!(result.is_error, Some(true), "{}", text(&result));
    assert!(text(&result).contains('7'));
}

#[tokio::test]
async fn rejects_oversized_file_from_allowed_dir() {
    let allowed = temp_dir("allow-big");
    let file = allowed.join("big.bin");
    std::fs::write(&file, vec![0u8; 64]).unwrap();

    let (_mock, server) = fixture(&[
        ("TAIGA_ALLOWED_UPLOAD_DIRS", allowed.to_str().unwrap()),
        ("TAIGA_MAX_UPLOAD_BYTES", "8"),
    ])
    .await;
    let mut params = base64_params();
    params.content_base64 = None;
    params.file_path = Some(file.to_str().unwrap().to_string());
    params.filename = None;

    let result = server.tasks_attachment_create(Parameters(params)).await;
    assert_eq!(result.is_error, Some(true));
    assert!(text(&result).contains("limit 8"), "{}", text(&result));
}

#[cfg(unix)]
#[tokio::test]
async fn rejects_directory_upload_target() {
    let allowed = temp_dir("allow-dir");
    let dir = allowed.join("nested");
    std::fs::create_dir_all(&dir).unwrap();

    let (_mock, server) =
        fixture(&[("TAIGA_ALLOWED_UPLOAD_DIRS", allowed.to_str().unwrap())]).await;
    let mut params = base64_params();
    params.content_base64 = None;
    params.file_path = Some(dir.to_str().unwrap().to_string());
    params.filename = None;

    let result = server.tasks_attachment_create(Parameters(params)).await;
    assert_eq!(result.is_error, Some(true));
    assert!(
        text(&result).contains("not a regular file"),
        "{}",
        text(&result)
    );
}

#[cfg(unix)]
#[tokio::test]
async fn rejects_fifo_upload_target_without_blocking() {
    let allowed = temp_dir("allow-fifo");
    let fifo = allowed.join("pipe");
    let created = std::process::Command::new("mkfifo")
        .arg(&fifo)
        .status()
        .map(|status| status.success())
        .unwrap_or(false);
    if !created {
        return;
    }

    let (_mock, server) =
        fixture(&[("TAIGA_ALLOWED_UPLOAD_DIRS", allowed.to_str().unwrap())]).await;
    let mut params = base64_params();
    params.content_base64 = None;
    params.file_path = Some(fifo.to_str().unwrap().to_string());
    params.filename = None;

    let result = tokio::time::timeout(
        std::time::Duration::from_secs(5),
        server.tasks_attachment_create(Parameters(params)),
    )
    .await
    .expect("fifo upload must not block");
    assert_eq!(result.is_error, Some(true));
    assert!(
        text(&result).contains("not a regular file"),
        "{}",
        text(&result)
    );
}

#[tokio::test]
async fn rejects_oversized_base64_payload() {
    let (_mock, server) = fixture(&[("TAIGA_MAX_UPLOAD_BYTES", "8")]).await;
    let mut params = base64_params();
    params.content_base64 = Some(STANDARD.encode(vec![0u8; 64]));
    let result = server
        .userstories_attachment_create(Parameters(params))
        .await;
    assert_eq!(result.is_error, Some(true));
    assert!(text(&result).contains("too large"));
}

#[tokio::test]
async fn updates_attachment_description() {
    let (mock, server) = fixture(&[]).await;
    Mock::given(method("PATCH"))
        .and(path("/api/v1/tasks/attachments/5"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({"id": 5, "description": "new"})),
        )
        .mount(&mock)
        .await;

    let result = server
        .tasks_attachment_update(Parameters(AttachmentUpdateParams {
            id: 5,
            description: Some("new".to_string()),
            is_deprecated: None,
        }))
        .await;
    assert_ne!(result.is_error, Some(true), "{}", text(&result));
    assert!(text(&result).contains("new"));
}

#[tokio::test]
async fn delete_requires_destructive_opt_in() {
    let (_mock, server) = fixture(&[]).await;
    let result = server
        .issues_attachment_delete(Parameters(IdParams { id: 1 }))
        .await;
    assert_eq!(result.is_error, Some(true));
    assert!(text(&result).contains("TAIGA_ENABLE_DESTRUCTIVE"));
}

#[tokio::test]
async fn delete_succeeds_when_enabled() {
    let (mock, server) = fixture(&[("TAIGA_ENABLE_DESTRUCTIVE", "true")]).await;
    Mock::given(method("DELETE"))
        .and(path("/api/v1/userstories/attachments/3"))
        .respond_with(ResponseTemplate::new(204))
        .mount(&mock)
        .await;

    let result = server
        .userstories_attachment_delete(Parameters(IdParams { id: 3 }))
        .await;
    assert_ne!(result.is_error, Some(true), "{}", text(&result));
    assert!(text(&result).contains("deleted successfully"));
}

#[tokio::test]
async fn read_only_blocks_uploads() {
    let (_mock, server) = fixture(&[("TAIGA_READ_ONLY", "true")]).await;
    let result = server
        .userstories_attachment_create(Parameters(base64_params()))
        .await;
    assert_eq!(result.is_error, Some(true));
    assert!(text(&result).contains("read-only"));
}
