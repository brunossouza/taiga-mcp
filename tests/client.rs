use std::collections::BTreeMap;

use serde_json::json;
use wiremock::matchers::{header, method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

use taiga_mcp::client::{Query, TaigaClient};
use taiga_mcp::config::Config;

fn config_for(base_url: &str, extra: &[(&str, &str)]) -> Config {
    let mut map = BTreeMap::from([
        ("TAIGA_URL".to_string(), base_url.to_string()),
        ("TAIGA_USERNAME".to_string(), "user".to_string()),
        ("TAIGA_PASSWORD".to_string(), "secret".to_string()),
        ("TAIGA_MAX_RETRIES".to_string(), "1".to_string()),
    ]);
    for (key, value) in extra {
        map.insert((*key).to_string(), (*value).to_string());
    }
    Config::from_map(&map).expect("valid config")
}

fn client(base_url: &str) -> TaigaClient {
    TaigaClient::new(&config_for(base_url, &[])).expect("client")
}

fn login_mock(token: &str) -> Mock {
    Mock::given(method("POST"))
        .and(path("/api/v1/auth"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "auth_token": token,
            "refresh": "refresh-token"
        })))
}

#[tokio::test]
async fn logs_in_and_sends_bearer_token() {
    let server = MockServer::start().await;
    login_mock("token-1").mount(&server).await;

    Mock::given(method("GET"))
        .and(path("/api/v1/projects"))
        .and(header("authorization", "Bearer token-1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([{"id": 1}])))
        .mount(&server)
        .await;

    let client = client(&server.uri());
    let response = client.get("/projects", &Query::new()).await.unwrap();
    assert_eq!(response.data[0]["id"], 1);
}

#[tokio::test]
async fn searches_projects_by_slug_with_query_params() {
    let server = MockServer::start().await;
    login_mock("token-1").mount(&server).await;

    Mock::given(method("GET"))
        .and(path("/api/v1/projects/by_slug"))
        .and(query_param("slug", "demo"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"id": 7, "slug": "demo"})))
        .mount(&server)
        .await;

    let client = client(&server.uri());
    let mut query = Query::new();
    query.insert("slug", "demo");
    let response = client.get("/projects/by_slug", &query).await.unwrap();
    assert_eq!(response.data["id"], 7);
}

#[tokio::test]
async fn refreshes_token_after_unauthorized() {
    let server = MockServer::start().await;
    login_mock("stale").mount(&server).await;

    Mock::given(method("POST"))
        .and(path("/api/v1/auth/refresh"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "auth_token": "fresh",
            "refresh": "refresh-token"
        })))
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path("/api/v1/projects"))
        .and(header("authorization", "Bearer stale"))
        .respond_with(ResponseTemplate::new(401))
        .with_priority(1)
        .up_to_n_times(1)
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path("/api/v1/projects"))
        .and(header("authorization", "Bearer fresh"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([{"id": 2}])))
        .with_priority(2)
        .mount(&server)
        .await;

    let client = client(&server.uri());
    let response = client.get("/projects", &Query::new()).await.unwrap();
    assert_eq!(response.data[0]["id"], 2);
}

#[tokio::test]
async fn maps_conflicts_to_actionable_error() {
    let server = MockServer::start().await;
    login_mock("token-1").mount(&server).await;

    Mock::given(method("PATCH"))
        .and(path("/api/v1/userstories/1"))
        .respond_with(
            ResponseTemplate::new(409).set_body_json(json!({"version": ["invalid version"]})),
        )
        .mount(&server)
        .await;

    let client = client(&server.uri());
    let error = client
        .patch("/userstories/1", &json!({"version": 1, "subject": "x"}))
        .await
        .unwrap_err();
    let message = error.to_string();
    assert!(message.contains("version conflict"));
    assert!(message.contains("retry"));
}

#[tokio::test]
async fn retries_transient_server_errors() {
    let server = MockServer::start().await;
    login_mock("token-1").mount(&server).await;

    Mock::given(method("GET"))
        .and(path("/api/v1/projects"))
        .respond_with(ResponseTemplate::new(503))
        .with_priority(1)
        .up_to_n_times(1)
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path("/api/v1/projects"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([{"id": 3}])))
        .with_priority(2)
        .mount(&server)
        .await;

    let client = client(&server.uri());
    let response = client.get("/projects", &Query::new()).await.unwrap();
    assert_eq!(response.data[0]["id"], 3);
}

#[tokio::test]
async fn surfaces_pagination_metadata() {
    let server = MockServer::start().await;
    login_mock("token-1").mount(&server).await;

    Mock::given(method("GET"))
        .and(path("/api/v1/userstories"))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("x-paginated", "true")
                .insert_header("x-paginated-by", "30")
                .insert_header("x-pagination-count", "31")
                .insert_header("x-pagination-current", "1")
                .insert_header("x-pagination-next", "2")
                .set_body_json(json!([{"id": 10}])),
        )
        .mount(&server)
        .await;

    let client = client(&server.uri());
    let mut query = Query::new();
    query.insert("project", 1);
    let response = client.get("/userstories", &query).await.unwrap();
    let pagination = response.pagination.expect("pagination");
    assert_eq!(pagination.count, Some(31));
    assert_eq!(pagination.next.as_deref(), Some("2"));
}

#[tokio::test]
async fn fetch_all_collects_every_page() {
    let server = MockServer::start().await;
    login_mock("token-1").mount(&server).await;

    Mock::given(method("GET"))
        .and(path("/api/v1/tasks"))
        .and(query_param("page", "1"))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("x-paginated", "true")
                .insert_header("x-paginated-by", "1")
                .insert_header("x-pagination-count", "2")
                .insert_header("x-pagination-next", "2")
                .set_body_json(json!([{"id": 1}])),
        )
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path("/api/v1/tasks"))
        .and(query_param("page", "2"))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("x-paginated", "true")
                .insert_header("x-paginated-by", "1")
                .insert_header("x-pagination-count", "2")
                .set_body_json(json!([{"id": 2}])),
        )
        .mount(&server)
        .await;

    let client = TaigaClient::new(&config_for(&server.uri(), &[("TAIGA_PAGE_SIZE", "1")])).unwrap();
    let mut query = Query::new();
    query.insert("project", 1);
    let data = client.get_all("/tasks", &query, 5).await.unwrap();
    assert_eq!(data.as_array().unwrap().len(), 2);
}

#[tokio::test]
async fn rejects_oversized_responses() {
    let server = MockServer::start().await;
    login_mock("token-1").mount(&server).await;

    Mock::given(method("GET"))
        .and(path("/api/v1/projects"))
        .respond_with(ResponseTemplate::new(200).set_body_string("x".repeat(2048)))
        .mount(&server)
        .await;

    let client = TaigaClient::new(&config_for(
        &server.uri(),
        &[("TAIGA_MAX_RESPONSE_BYTES", "100")],
    ))
    .unwrap();
    assert!(client.get("/projects", &Query::new()).await.is_err());
}

#[tokio::test]
async fn aborts_streamed_responses_at_the_limit() {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let total: usize = 16 * 1024 * 1024;

    let server = tokio::spawn(async move {
        let (mut socket, _) = listener.accept().await.unwrap();
        let mut request = Vec::new();
        let mut buf = [0u8; 1024];
        while !request.ends_with(b"\r\n\r\n") {
            let read = socket.read(&mut buf).await.unwrap_or(0);
            if read == 0 {
                break;
            }
            request.extend_from_slice(&buf[..read]);
        }
        socket
            .write_all(
                b"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nTransfer-Encoding: chunked\r\n\r\n",
            )
            .await
            .unwrap();
        let chunk = vec![b'x'; 1024];
        let framing = format!("{:x}\r\n", chunk.len());
        let mut written = 0usize;
        while written < total {
            if socket.write_all(framing.as_bytes()).await.is_err()
                || socket.write_all(&chunk).await.is_err()
                || socket.write_all(b"\r\n").await.is_err()
            {
                break;
            }
            written += chunk.len();
        }
        written
    });

    let config = Config::from_map(&BTreeMap::from([
        ("TAIGA_URL".to_string(), format!("http://{address}")),
        ("TAIGA_API_TOKEN".to_string(), "token".to_string()),
        ("TAIGA_MAX_RESPONSE_BYTES".to_string(), "256".to_string()),
    ]))
    .unwrap();
    let client = TaigaClient::new(&config).unwrap();

    let error = client
        .get("/projects", &Query::new())
        .await
        .expect_err("oversized streamed response must fail");
    assert!(error.to_string().contains("limit 256"), "{error}");

    let written = server.await.unwrap();
    assert!(
        written < total / 2,
        "client buffered the whole streamed body before rejecting it ({written} bytes written)"
    );
}
