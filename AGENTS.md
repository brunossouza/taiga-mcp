# AGENTS.md

Fontes normativas: `CONTRIBUTING.md` (Git Flow/SemVer) e `docs/STABILITY.md` (contrato público).

## Comandos

```bash
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
```

- Teste único: `cargo test --test updates userstories_update_sends_only_provided_fields`.
- Catálogo completo de tools: `cargo test --test tool_calls`.
- Após mudança intencional de contrato (nome, descrição, schema ou anotação de tool):
  ```bash
  UPDATE_SNAPSHOTS=1 cargo test --test schema
  UPDATE_DOCS=1 cargo test --test docs
  ```
- E2E é o único que precisa de Taiga real (`#[ignore]`):
  `TAIGA_E2E_URL=... TAIGA_E2E_USERNAME=... TAIGA_E2E_PASSWORD=... ./scripts/e2e.sh`.
- MSRV 1.88 / edition 2024 (`Cargo.toml`). O CI roda `quality` (fmt, clippy, test) e `msrv` (`cargo check --all-targets` no 1.88).

## Arquitetura

- Crate único: lib `taiga_mcp` + bin `taiga-mcp`. `src/main.rs` só trata CLI e transporte; `src/lib.rs` reexporta `TaigaServer`, `TaigaClient`, `Config`.
- `src/config.rs`: configuração por env (`TAIGA_URL`, `TAIGA_USERNAME` e `TAIGA_PASSWORD` obrigatórias). Testes usam `Config::from_map` em vez do ambiente. `.env` é gitignored; `.mise.toml` carrega `.env` automaticamente, `cargo` puro não.
- `src/client/`: HTTP, auth/refresh, retry, paginação. `Config.base_url` já inclui `/api/v1`, então paths de tool são relativos (`/projects`, nunca `/api/v1/projects`).
- `src/mcp/`: `TaigaServer` (`mod.rs`), structs de entrada (`params.rs`), guardas `ensure_write`/`ensure_destructive` (`policy.rs`), respostas (`response.rs`) e Streamable HTTP em `/mcp` (`http.rs`).
- `src/tools/`: um módulo por domínio Taiga, cada um com `#[tool_router]`/`#[tool]`. `tools/mod.rs` define `CORE_TOOLS` (69) e `EXTRA_TOOLS`, os helpers de request (`body`, `object`, `opt_value`, `update_body`, `fetch_list`) e `src/mcp/mod.rs::tool_router()` mergeia os routers e aplica `TAIGA_TOOLSET`/`TAIGA_DISABLED_TOOLS`.
- Stdio: JSON-RPC em stdout, logs (`tracing`) sempre em stderr. Nunca use `println!` no código do servidor.

## Regras ao alterar tools

- Nomes, descrições, JSON Schemas e anotações são contrato público congelado (SemVer). Mudança de contrato exige atualizar snapshot e `docs/tools.md` no mesmo PR, com bump MINOR/MAJOR conforme `docs/STABILITY.md`.
- Toda tool `#[tool]` precisa das quatro anotações explícitas: `read_only_hint`, `destructive_hint`, `idempotent_hint` e `open_world_hint` (`tests/stdio.rs` falha se faltar alguma).
- `tests/tools.rs` testa catálogo/schema, não comportamento; testes de comportamento de tools ficam nos arquivos de domínio com `wiremock`.
- `tests/tool_calls.rs` exige um caso para cada tool em `tests/tool_calls/cases.rs`, cobrindo exatamente `CORE_TOOLS ∪ EXTRA_TOOLS`. Ao adicionar/remover/renomear tool, atualize `cases.rs` junto com os arrays de `tools/mod.rs`.
- Contagens fixas de tools (`189` full, `69` core) também aparecem em `tests/stdio.rs`, `tests/tools.rs`, `README.md` e `docs/STABILITY.md`; procure por `189`/`69` ao mudar o catálogo.
- Em `src/mcp/params.rs`, comentários `///` viram descrições dos campos no JSON Schema. Respostas devem usar os helpers de `src/mcp/response.rs` (`finish`, `finish_list`, `finish_delete`, `finish_action`).
- PATCH/update deve usar `update_body(body(&params))`: ele remove `id` e entradas `null` de topo, pois a API do Taiga rejeita `null` em campos não enviados no PATCH. Não existe mais `without_id`. POSTs de criação continuam com `body(&params)`.
- Updates exigem `version` atual (OCC). Toda escrita/deleção deve chamar `self.policy().ensure_write()`/`ensure_destructive()` antes do request.
- Upload por `file_path` é restrito a `TAIGA_ALLOWED_UPLOAD_DIRS`; em testes, prefira `content_base64`.

## Testes

- `wiremock` 0.6. Fixture padrão: mock de `POST /api/v1/auth` + `TaigaServer::new(config(&mock.uri()))`.
- Use `body_json` para corpo exato (regressão de PATCH) e `body_partial_json` para subconjunto.
- `tests/schema.rs` e `tests/docs.rs` comparam o catálogo com `tests/snapshots/tools.json` e `docs/tools.md`; falham se ficarem defasados.

## Git, release e idioma

- Git Flow: `feature/*` parte de `develop` e entra por squash; não commitar direto em `master`/`develop`. PRs exigem checks `quality` e `msrv`.
- Bump de versão só em `release/*` ou `hotfix/*`: atualizar `Cargo.toml`, a versão do pacote em `Cargo.lock` e a seção `## [X.Y.Z]` do `CHANGELOG.md` (o `release.yml` extrai as notas por ela); mergear com `--no-ff` em `master`; criar tag anotada `vX.Y.Z` (dispara a publicação dos binários); mergear `master` de volta em `develop`.
- Documentação, CHANGELOG e README são em pt-BR; código, comentários e commits são em inglês, com Conventional Commits (tipos/escopos em `CONTRIBUTING.md`).
- Remoto: `brunossouza/taiga-mcp` (`origin`).
