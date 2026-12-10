//! Keeps `docs/tools.md` in sync with the tool catalog.
//!
//! Regenerate with `UPDATE_DOCS=1 cargo test --test docs`.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::PathBuf;

use taiga_mcp::TaigaServer;
use taiga_mcp::config::Config;

fn server() -> TaigaServer {
    let map = std::collections::BTreeMap::from([
        ("TAIGA_URL".to_string(), "https://taiga.invalid".to_string()),
        ("TAIGA_USERNAME".to_string(), "user".to_string()),
        ("TAIGA_PASSWORD".to_string(), "secret".to_string()),
    ]);
    TaigaServer::new(Config::from_map(&map).expect("config")).expect("server")
}

fn docs_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("docs/tools.md")
}

fn domain(name: &str) -> &str {
    name.split('_').nth(1).unwrap_or("other")
}

fn render() -> String {
    let router = server().tool_router();
    let mut tools = router.list_all();
    tools.sort_by(|left, right| left.name.cmp(&right.name));

    let mut grouped: BTreeMap<&str, Vec<_>> = BTreeMap::new();
    for tool in &tools {
        grouped.entry(domain(&tool.name)).or_default().push(tool);
    }

    let mut out = String::new();
    let _ = writeln!(out, "# Referência de tools\n");
    let _ = writeln!(
        out,
        "{} tools. Gerado a partir do catálogo em tempo de execução — não edite à mão.\n",
        tools.len()
    );
    let _ = writeln!(
        out,
        "Regenere com `UPDATE_DOCS=1 cargo test --test docs` após mudar nomes, \
         descrições ou parâmetros.\n"
    );
    let _ = writeln!(
        out,
        "> A partir da 1.0.0 estes nomes e schemas são o contrato público. \
         Veja [STABILITY.md](STABILITY.md).\n"
    );

    for (domain, tools) in grouped {
        let _ = writeln!(out, "## {domain}\n");
        for tool in tools {
            let description = tool
                .description
                .as_deref()
                .unwrap_or("(sem descrição)")
                .replace('\n', " ");
            let _ = writeln!(out, "### `{}`\n", tool.name);
            let _ = writeln!(out, "{description}\n");

            let required: Vec<&str> = tool
                .input_schema
                .get("required")
                .and_then(|value| value.as_array())
                .map(|values| values.iter().filter_map(|value| value.as_str()).collect())
                .unwrap_or_default();
            if required.is_empty() {
                let _ = writeln!(out, "Parâmetros obrigatórios: —\n");
            } else {
                let _ = writeln!(out, "Parâmetros obrigatórios: {}\n", required.join(", "));
            }
        }
    }

    out
}

#[test]
fn tools_reference_is_up_to_date() {
    let rendered = render();
    let path = docs_path();

    if std::env::var("UPDATE_DOCS").is_ok() {
        std::fs::create_dir_all(path.parent().expect("docs dir")).expect("create docs dir");
        std::fs::write(&path, rendered).expect("write docs/tools.md");
        return;
    }

    let current = std::fs::read_to_string(&path).unwrap_or_else(|error| {
        panic!(
            "missing {}: {error}. Generate it with UPDATE_DOCS=1 cargo test --test docs",
            path.display()
        )
    });
    assert!(
        current == rendered,
        "docs/tools.md is stale; run UPDATE_DOCS=1 cargo test --test docs"
    );
}
