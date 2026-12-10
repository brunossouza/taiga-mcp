//! End-to-end test against a live Taiga instance.
//!
//! Opt-in only:
//!
//! ```bash
//! TAIGA_E2E_URL=https://taiga.example.com \
//! TAIGA_E2E_USERNAME=user TAIGA_E2E_PASSWORD=secret \
//!   cargo test --test e2e -- --ignored --nocapture
//! ```
//!
//! `scripts/e2e.sh` wraps the same command.

use std::collections::BTreeMap;

use serde_json::json;

use taiga_mcp::client::{Query, TaigaClient};
use taiga_mcp::config::Config;

fn e2e_client() -> Option<TaigaClient> {
    let url = std::env::var("TAIGA_E2E_URL").ok()?;
    let username = std::env::var("TAIGA_E2E_USERNAME").ok()?;
    let password = std::env::var("TAIGA_E2E_PASSWORD").ok()?;

    let map = BTreeMap::from([
        ("TAIGA_URL".to_string(), url),
        ("TAIGA_USERNAME".to_string(), username),
        ("TAIGA_PASSWORD".to_string(), password),
    ]);
    let config = Config::from_map(&map).ok()?;
    TaigaClient::new(&config).ok()
}

#[tokio::test]
#[ignore = "requires a live Taiga instance (TAIGA_E2E_* variables)"]
async fn project_lifecycle() {
    let Some(client) = e2e_client() else {
        eprintln!("skipping: set TAIGA_E2E_URL, TAIGA_E2E_USERNAME and TAIGA_E2E_PASSWORD");
        return;
    };

    let suffix = std::process::id();
    let project_name = format!("taiga-mcp e2e {suffix}");

    let me = client
        .get("/users/me", &Query::new())
        .await
        .expect("authenticate");
    assert!(
        me.data["id"].is_number(),
        "unexpected /users/me: {}",
        me.data
    );
    eprintln!("authenticated as {}", me.data["username"]);

    let project = client
        .post(
            "/projects",
            &json!({
                "name": project_name,
                "description": "created by taiga-mcp e2e tests",
                "is_issues_activated": true,
                "is_backlog_activated": true,
            }),
        )
        .await
        .expect("create project");
    let project_id = project.data["id"].as_i64().expect("project id");
    eprintln!("created project {project_id}");

    let outcome: Result<(), Box<dyn std::error::Error>> = async {
        let story = client
            .post(
                "/userstories",
                &json!({"project": project_id, "subject": "E2E story"}),
            )
            .await?;
        let story_id = story.data["id"].as_i64().expect("story id");
        let version = story.data["version"].as_u64().expect("story version");

        let updated = client
            .patch(
                &format!("/userstories/{story_id}"),
                &json!({"subject": "E2E story (updated)", "version": version}),
            )
            .await?;
        assert_eq!(updated.data["subject"], "E2E story (updated)");

        let mut query = Query::new();
        query.insert("project", project_id);
        let stories = client.get("/userstories", &query).await?;
        let found = stories
            .data
            .as_array()
            .expect("user stories array")
            .iter()
            .any(|story| story["id"].as_i64() == Some(story_id));
        assert!(found, "created story not returned by /userstories");

        client
            .post(
                "/tasks",
                &json!({"project": project_id, "subject": "E2E task"}),
            )
            .await?;
        client
            .post(
                "/issues",
                &json!({"project": project_id, "subject": "E2E issue"}),
            )
            .await?;

        let stats = client
            .get(&format!("/projects/{project_id}/stats"), &Query::new())
            .await?;
        assert!(stats.data.is_object(), "unexpected stats payload");

        let mut search_query = Query::new();
        search_query
            .insert("project", project_id)
            .insert("text", "E2E");
        client.get("/search", &search_query).await?;

        Ok(())
    }
    .await;

    let cleanup = client.delete(&format!("/projects/{project_id}")).await;
    assert!(
        cleanup.is_ok(),
        "failed to delete e2e project {project_id}: {:?}",
        cleanup.err()
    );

    if let Err(error) = outcome {
        panic!("e2e lifecycle failed: {error}");
    }
    eprintln!("project {project_id} deleted");
}
