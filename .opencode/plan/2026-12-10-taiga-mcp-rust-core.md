# Plano de execução — `taiga-mcp` em Rust (núcleo v0.1 → v1.0)

**Objetivo:** MCP server em Rust inspirado em `illodev/taiga-mcp` (TypeScript), cobrindo a API v1 do Taiga (`https://docs.taiga.io/api.html`).

**Escopo do primeiro ciclo:** núcleo — Projects, User Stories, Tasks, Issues (69 tools de paridade + extras opcionais).
**Fora do primeiro ciclo:** epics, milestones, wiki, memberships, roles, statuses, custom attributes, history, search, timeline, resolver, webhooks, export/import (backlog futuro, M2/M3).

## 0. Status de execução

- [x] **v0.1.0** (`v0.1.0`, 2026-12-10) — Épicos 0, 1 e 2 concluídos; T3.1–T3.4
      entregues (69 tools de paridade) + `taiga_userstories_bulk_update_milestone`;
      testes unitários/`wiremock`/paridade; CI; README/CHANGELOG/CONTRIBUTING.
- [x] **v0.2.0** (`v0.2.0`, 2026-12-10) — T3.5 concluído: upload/edição/exclusão de
      anexos nos três domínios do núcleo (9 tools), sandbox de upload, base64,
      limite de tamanho e 13 testes novos.
- [x] **v0.3.0** (`v0.3.0`, 2026-12-10) — T3.10/T3.11/T3.12 concluídos: 23 tools de
      epics (CRUD, relacionamento com user stories, anexos) e 9 de milestones.
- [x] **v0.4.0** (`v0.4.0`, 2026-12-10) — T3.19/T3.20/memberships/roles/users
      concluídos: 37 tools novas (wiki 18, memberships 6, roles 5, users 8).
- [x] **v0.5.0** (`v0.5.0`, 2026-12-10) — T3.16/T3.17/T3.18 concluídos com tools
      genéricas: taxonomias (6), custom attributes (7), resolver (7), search (1),
      timeline (3).
- [x] **v0.6.0** (`v0.6.0`, 2026-12-10) — T3.21/T3.22/T3.23 concluídos com tools
      genéricas de history (6), webhooks (9) e export/import (2).
- [x] **v0.7.0** (`v0.7.0`, 2026-12-10) — transporte Streamable HTTP, Dockerfile +
      compose, release de binários e hardening (Host allowlist, limite de corpo,
      shutdown gracioso).
- [x] **v0.8.0** (`v0.8.0`, 2026-12-10) — T4.3/T4.4/T4.5 concluídos: snapshot
      dourado das 189 tools, conformidade MCP via binário stdio e E2E opcional
      (`scripts/e2e.sh`). E2E com Taiga em Docker não executado (Docker indisponível
      na máquina), mas o teste e o script estão prontos.
- [x] **v0.8.1** (`v0.8.1`, 2026-12-10) — empacotamento adaptado a Podman
      (`Containerfile`, `compose.yaml`, docs) e imagem validada com
      `podman build`/`podman run`.
- [x] **v1.0.0** (`v1.0.0`, 2026-12-10) — contrato público congelado: política de
      estabilidade (`docs/STABILITY.md`), referência gerada (`docs/tools.md`), política
      de segurança (`SECURITY.md`) e testes de sincronia do contrato.

---

## 1. Stack

| Item | Escolha | Observação |
|---|---|---|
| SDK MCP | `rmcp = "=3.13"` (`server`, `macros`, `schemars`, `transport-io`, `transport-streamable-http-server`) | SDK oficial; MSRV 1.88 |
| Runtime | `tokio 1.54` (`rt-multi-thread`, `macros`, `signal`) | |
| HTTP | `reqwest 0.13` (`rustls-tls`, `json`, `multipart`, `gzip`, `stream`) | TLS puro Rust |
| Serde/Schema | `serde`, `serde_json`, `schemars 1.2` | schema das tools via derive |
| Erros/Logs | `thiserror 2`, `tracing`, `tracing-subscriber` | logs **só em stderr** |
| CLI | `clap 4` | `--transport`, `--log-level` |
| Testes | `wiremock 0.6`, `insta`, `tokio::test` | |
| MSRV | 1.88, edition 2024 | |

## 2. Estrutura de código

```
src/
├── main.rs                 # CLI + bootstrap + transporte
├── config.rs               # env vars, validação, redaction
├── error.rs                # TaigaError -> CallToolResult::error
├── client/
│   ├── mod.rs              # TaigaClient (builder + verbos)
│   ├── auth.rs             # login, refresh, single-flight
│   ├── pagination.rs       # x-pagination-*, all=true
│   └── retry.rs            # 429/5xx, backoff, semáforo
├── mcp/
│   ├── mod.rs              # servidor rmcp + instruções
│   ├── params.rs           # Id, Version, PageParams, filtros comuns
│   ├── response.rs         # ok_json/ok_msg/tool_error
│   └── policy.rs           # read-only, destructive gate, toolsets
└── tools/
    ├── mod.rs
    ├── projects.rs
    ├── userstories.rs
    ├── tasks.rs
    ├── issues.rs
    └── attachments.rs      # helper multipart compartilhado
```

## 3. Convenções transversais

- Nome das tools: `taiga_<domínio>_<ação>` (paridade com a referência).
- Sucesso: JSON pretty em `ContentBlock::text`. Falha: `CallToolResult::error` (nunca erro de protocolo).
- Update: `version: u32` **obrigatório** (OCC do Taiga) + mensagem clara ao receber 409.
- Listagem: `page`, `page_size`, `all` (usa `x-disable-pagination`, com cap).
- Filtros: campos comuns tipados + `filters: Option<Map<String, Value>>` para filtros `__` (`status__is_closed`, `assigned_to`, `epic`, `milestone`, `tags__icontains`).
- Segurança: `TAIGA_READ_ONLY=1` bloqueia escrita; upload restrito a `TAIGA_ALLOWED_UPLOAD_DIRS`.
- Logs nunca em stdout (stdout = canal do protocolo).

---

## 4. Git Flow + SemVer (regras de execução)

### 4.1 Branches

| Branch | Papel | Regras |
|---|---|---|
| `master` | produção | só recebe merge de `release/*` e `hotfix/*`; **todo merge é tagueado** |
| `develop` | integração | base de todas as features; sempre verde (CI) |
| `feature/<task-id>-<slug>` | nova funcionalidade | nasce de `develop`; PR para `develop`; squash merge |
| `release/<X.Y.Z>` | estabilização | nasce de `develop`; só `fix`/`docs`/`chore` aqui; merge em `master` (tag) **e** em `develop` |
| `hotfix/<X.Y.Z>` | correção urgente | nasce de `master`; merge em `master` (tag) **e** em `develop` |

- Prefixos: `feature/`, `release/`, `hotfix/` (nunca `feature/x` direto de `master`).
- Merge em `develop`/`master`: `--no-ff` (mantém o histórico do fluxo).
- Releases: `master` é mergeado de volta em `develop` após o tag (evita divergência).
- Bootstrap: criar commit inicial em `master` (`chore: bootstrap cargo skeleton`), então criar `develop` a partir de `develop`.

### 4.2 Commits (Conventional Commits)

`<tipo>(<escopo>): <descrição>` — tipos: `feat`, `fix`, `docs`, `test`, `refactor`, `perf`, `build`, `ci`, `chore`.
Escopos: `config`, `client`, `auth`, `mcp`, `projects`, `userstories`, `tasks`, `issues`, `attachments`, `docs`, `ci`.

### 4.3 SemVer

`MAJOR.MINOR.PATCH` com a série `0.x` = API instável (padrão pré-1.0):

| Mudança | Impacto | Exemplo |
|---|---|---|
| Novo domínio de tools / nova tool | MINOR | `0.2.0 → 0.3.0` |
| Nova flag/env var compatível | MINOR | `0.3.0 → 0.3.1`? não → MINOR |
| Correção de path/parâmetro/erro | PATCH | `0.3.0 → 0.3.1` |
| Renomear/remover tool, mudar assinatura, mudar default | MAJOR (`1.0.0` ou `0.x.0` + nota) | `0.3.0 → 1.0.0` |
| Internal-only (refactor, ci, docs) | sem bump de versão publicada; entra na próxima release | — |

- Versão canônica: `Cargo.toml` (`workspace.package.version`).
- Tags: `vX.Y.Z` (anotada, `git tag -a`). Pré-releases: `v0.5.0-rc.1`.
- `CHANGELOG.md` via `git-cliff`/`cargo-release`, gerado a partir de Conventional Commits.
- `cargo release` cuida de bump + tag + push; nunca bump manual em PR de feature.
- Regra de ouro: **bump só na `release/*`** (ou `hotfix/*`), nunca em `feature/*`.

### 4.4 Trem de releases (escopo núcleo)

| Versão | Branch | Conteúdo | Tag |
|---|---|---|---|
| `0.1.0` | `release/0.1.0` | Fundação + client + núcleo MCP (E0, E1, E2) | `v0.1.0` |
| `0.2.0` | `release/0.2.0` | Projects (18 tools) | `v0.2.0` |
| `0.3.0` | `release/0.3.0` | User Stories (19 tools) | `v0.3.0` |
| `0.4.0` | `release/0.4.0` | Tasks (16 tools) | `v0.4.0` |
| `0.5.0` | `release/0.5.0` | Issues (16 tools) | `v0.5.0` |
| `0.6.0` | `release/0.6.0` | Attachments (create/edit/delete) + hardenings | `v0.6.0` |
| `0.7.0` | `release/0.7.0` | Testes E2E, Docker, CI, docs, release de binários | `v0.7.0` |
| `1.0.0` | futura | Paridade M2/M3 + congelamento de nomes/assinaturas das tools | `v1.0.0` |

Regra de preview: `v0.x.0-rc.N` antes de cada release; `-beta.N` para testes externos.

---

## 5. Tarefas

Formato: **ID — tarefa** · esforço (P/M/G) · branch · critério de aceite (CA).

### Épico 0 — Fundação (`feature/…` → `release/0.1.0`)

- [ ] **T0.1 — Scaffold Cargo (lib + bin)** · P · `feature/t0-1-scaffold` · CA: binário `taiga-mcp` + lib, `rust-version = "1.88"`, `rust-toolchain.toml`, perfil release (`lto`, `strip`), `cargo check` limpo. Commit inicial em `master` e criação de `develop`.
- [ ] **T0.2 — Configuração por env** · M · `feature/t0-2-config` · CA: `TAIGA_URL`, `TAIGA_USERNAME`, `TAIGA_PASSWORD`, `TAIGA_API_TOKEN`, `TAIGA_TOKEN_TYPE` (`Bearer`/`Application`), `TAIGA_LANGUAGE`, `TAIGA_TIMEOUT`, `TAIGA_PAGE_SIZE`, `TAIGA_TOOLSET`, `TAIGA_READ_ONLY`; normalização de `/api/v1`; `Debug` mascarado; testes de validação.
- [ ] **T0.3 — CLI `clap`** · P · `feature/t0-3-cli` · CA: `--transport stdio|http`, `--bind`, `--log-level`, `--version`; default stdio; stdout 100% limpo.
- [ ] **T0.4 — Erros + observabilidade** · P · `feature/t0-4-errors` · CA: `TaigaError` (rede, auth, HTTP, OCC, parse, config) com `thiserror`; `tracing` em stderr; `.env.example`; `.gitignore` cobre `.env`.
- [ ] **T0.5 — Baseline de qualidade** · P · `feature/t0-5-baseline` · CA: `cargo fmt --check` e `cargo clippy -- -D warnings` verdes; CI mínima rodando em `develop`.

### Épico 1 — Cliente HTTP do Taiga

- [ ] **T1.1 — `TaigaClient` (builder)** · M · `feature/t1-1-client-builder` · CA: timeouts, pool, `User-Agent`, gzip, join de URL sem barra dupla, rustls.
- [ ] **T1.2 — Login e refresh** · M · `feature/t1-2-auth` · CA: `POST /auth` (`type: normal`), cache de `auth_token`/`refresh` em `RwLock`, `POST /auth/refresh`, retry único em 401, **single-flight** (sem logins concorrentes).
- [ ] **T1.3 — Modos de token** · P · `feature/t1-3-token-modes` · CA: usuário/senha, token estático (`Authorization: Bearer`), application token (`Authorization: Application`).
- [ ] **T1.4 — Verbos e query string** · M · `feature/t1-4-verbs` · CA: GET/POST/PUT/PATCH/DELETE, arrays por vírgula, `Accept-Language`, `x-disable-pagination`, 204 sem corpo.
- [ ] **T1.5 — Paginação** · M · `feature/t1-5-pagination` · CA: parse de `x-paginated`, `x-pagination-count/current/next/prev`; tipo `Paginated<T>`; `all=true` com cap.
- [ ] **T1.6 — OCC (`version`)** · P · `feature/t1-6-occ` · CA: `version` no corpo de update; 409 → mensagem "faça get e reenvie com a versão atual"; sem retry automático.
- [ ] **T1.7 — Retry/backoff + concorrência** · M · `feature/t1-7-retry` · CA: 429 com `Retry-After`, 5xx idempotente com jitter, máximo configurável, semáforo.
- [ ] **T1.8 — Mapeamento e redaction de erros** · P · `feature/t1-8-error-map` · CA: status + método + path + corpo truncado; credenciais/tokens nunca aparecem; testes unitários.

### Épico 2 — Núcleo MCP

- [ ] **T2.1 — Servidor `rmcp`** · M · `feature/t2-1-server` · CA: `ServerInfo` (nome/versão/instruções), `#[tool_router(server_handler)]`; handshake OK no MCP Inspector.
- [ ] **T2.2 — Helpers de resposta** · P · `feature/t2-2-response` · CA: `ok_json`, `ok_msg`, `tool_error`; envelope opcional `{data, pagination}`; JSON inválido não derruba a tool.
- [ ] **T2.3 — Tipos compartilhados** · P · `feature/t2-3-params` · CA: `Id`, `ProjectId`, `Version`, `PageParams`, `NotifyLevel`, `AttachmentSource`, todos com `JsonSchema` + descrições.
- [ ] **T2.4 — Toolset/allowlist** · M · `feature/t2-4-toolset` · CA: `TAIGA_TOOLSET=core|full` e `TAIGA_DISABLED_TOOLS`; teste garantindo que tools desabilitadas não aparecem em `tools/list`.
- [ ] **T2.5 — Política read-only/destrutiva** · M · `feature/t2-5-policy` · CA: `TAIGA_READ_ONLY=1` bloqueia escrita; deletes exigem `TAIGA_ENABLE_DESTRUCTIVE=1`; teste por tool.
- [ ] **T2.6 — Instruções do servidor** · P · `feature/t2-6-instructions` · CA: texto sobre resolução de IDs, fluxo get→patch com `version`, paginação e limites.

### Épico 3 — Tools do núcleo (69 de paridade)

Base comum: `/api/v1`, auth Bearer. Extra opcional marcado com `+`.

**T3.1 — Projects (18)** · G · `feature/t3-1-projects` · CA: `taiga_projects_` `list`, `create`, `get`, `get_by_slug`, `update`, `delete`, `stats`, `member_stats`, `issues_stats`, `create_tag`, `edit_tag`, `delete_tag`, `like`, `unlike`, `fans`, `watch`, `unwatch`, `watchers`.
- Endpoints: `GET/POST /projects`; `GET/PATCH/DELETE /projects/{id}`; `GET /projects/by_slug?slug=`; `/projects/{id}/stats|member_stats|issues_stats`; `POST /projects/{id}/create_tag|edit_tag|delete_tag|like|unlike|watch|unwatch`; `GET /projects/{id}/fans|watchers`.
- Filtros de list: `member`, `is_featured`, `is_looking_for_people`, `is_backlog_activated`, `is_kanban_activated`, `order_by`.
- `+` `taiga_projects_get_modules` / `taiga_projects_update_modules` (`/projects/{id}/modules`).

**T3.2 — User Stories (19)** · G · `feature/t3-2-userstories` · CA: `list`, `create`, `get`, `get_by_ref`, `update`, `delete`, `bulk_create`, `bulk_update_backlog_order`, `bulk_update_sprint_order`, `bulk_update_kanban_order`, `filters_data`, `upvote`, `downvote`, `voters`, `watch`, `unwatch`, `watchers`, `attachments_list`, `attachment_get`.
- Endpoints: `GET/POST /userstories`; `GET/PATCH/DELETE /userstories/{id}`; `GET /userstories/by_ref?ref=&project=`; `POST /userstories/bulk_create`; `POST /userstories/bulk_update_{backlog,sprint,kanban}_order`; `GET /userstories/filters_data?project=`; `POST /userstories/{id}/{upvote,downvote,watch,unwatch}`; `GET /userstories/{id}/{voters,watchers}`; `GET /userstories/attachments?object_id=`; `GET /userstories/attachments/{id}`.
- Filtros: `project`, `status`, `assigned_to`, `epic`, `milestone`, `tags`, `owner`, `is_closed`, além de `filters` (`__`).
- `+` `bulk_update_milestone` (`POST /userstories/bulk_update_milestone`).

**T3.3 — Tasks (16)** · G · `feature/t3-3-tasks` · CA: `list`, `create`, `get`, `get_by_ref`, `update`, `delete`, `bulk_create`, `filters_data`, `upvote`, `downvote`, `voters`, `watch`, `unwatch`, `watchers`, `attachments_list`, `attachment_get`.
- Endpoints: `GET/POST /tasks`; `GET/PATCH/DELETE /tasks/{id}`; `GET /tasks/by_ref?ref=&project=`; `POST /tasks/bulk_create`; `GET /tasks/filters_data?project=`; `POST /tasks/{id}/{upvote,downvote,watch,unwatch}`; `GET /tasks/{id}/{voters,watchers}`; `GET /tasks/attachments?object_id=`; `GET /tasks/attachments/{id}`.
- Filtros: `project`, `user_story`, `status`, `assigned_to`, `milestone`, `tags`, `is_closed`.

**T3.4 — Issues (16)** · G · `feature/t3-4-issues` · CA: `list`, `create`, `get`, `get_by_ref`, `update`, `delete`, `bulk_create`, `filters_data`, `upvote`, `downvote`, `voters`, `watch`, `unwatch`, `watchers`, `attachments_list`, `attachment_get`.
- Endpoints: `GET/POST /issues`; `GET/PATCH/DELETE /issues/{id}`; `GET /issues/by_ref?ref=&project=`; `POST /issues/bulk_create`; `GET /issues/filters_data?project=`; `POST /issues/{id}/{upvote,downvote,watch,unwatch}`; `GET /issues/{id}/{voters,watchers}`; `GET /issues/attachments?object_id=`; `GET /issues/attachments/{id}`.
- Filtros: `project`, `status`, `type`, `priority`, `severity`, `assigned_to`, `milestone`, `tags`, `is_closed`.

**T3.5 — Attachments write (helper + 15 tools)** · M · `feature/t3-5-attachments` · CA: `taiga_<domínio>_attachment_create|update|delete` para `userstories`, `tasks`, `issues` (e `epics` quando M2); multipart `attached_file`, `object_id`, `project`, `description`, `is_deprecated`, `from_comment`; upload por caminho sandbox ou base64; cap de tamanho; download com cap.

**T3.6 — Snapshot de paridade** · P · `feature/t3-6-parity` · CA: teste compara os 69 nomes com a lista de referência; falha se faltar/sobrar; contagem por domínio (18/19/16/16).

### Épico 4 — Testes

- [ ] **T4.1 — Unitários do client** · M · `feature/t4-1-client-tests` · CA: URL/query, headers, paginação, OCC, redaction, retry.
- [ ] **T4.2 — `wiremock`** · M · `feature/t4-2-wiremock` · CA: 401→refresh→retry, 429 com `Retry-After`, 409, 204, multipart.
- [ ] **T4.3 — Snapshot das tools** · M · `feature/t4-3-schema-snapshots` · CA: `insta` sobre nome/descrição/schema; detecta duplicados.
- [ ] **T4.4 — E2E opcional (Docker)** · G · `feature/t4-4-e2e` · CA: `scripts/e2e.sh` sobe Taiga, testes `#[ignore]` via env, fluxo projeto→US→task→issue→comentário.
- [ ] **T4.5 — Conformidade MCP** · P · `feature/t4-5-mcp-conformance` · CA: `inspector --cli tools/list` + um `tools/call` de leitura no CI.

### Épico 5 — Empacotamento, CI e docs

- [ ] **T5.1 — Dockerfile multi-stage** · M · `feature/t5-1-docker` · CA: `cargo-chef`, imagem slim, non-root, binário estático.
- [ ] **T5.2 — docker-compose + `.env.example`** · P · `feature/t5-2-compose` · CA: `docker compose up` funcional.
- [ ] **T5.3 — CI GitHub Actions** · M · `feature/t5-3-ci` · CA: fmt, clippy `-D warnings`, test, MSRV 1.88, `cargo-deny`; rodar em PR para `develop`/`master`.
- [ ] **T5.4 — Release automatizada** · M · `feature/t5-4-release` · CA: `cargo-dist` com Linux x86_64/aarch64, macOS, Windows + checksums; workflow dispara em tag `v*`.
- [ ] **T5.5 — CHANGELOG + versionamento** · P · `feature/t5-5-changelog` · CA: `git-cliff` gerando `CHANGELOG.md` por tag; `cargo-release` configurado; doc de Git Flow no `CONTRIBUTING.md`.
- [ ] **T5.6 — README + docs** · M · `feature/t5-6-docs` · CA: README (env, toolset, read-only, exemplos), `docs/getting-started.md`, `docs/examples.md`, `docs/tools.md` gerado do catálogo.
- [ ] **T5.7 — Licença e templates** · P · `feature/t5-7-license` · CA: MIT, `SECURITY.md`, template de PR com checklist de SemVer.

### Épico 6 — Hardening

- [ ] **T6.1 — Revisão de segurança** · M · `feature/t6-1-security` · CA: TLS, redaction, stdout limpo, path traversal no upload, limite de resposta, SSRF documentado.
- [ ] **T6.2 — Resiliência** · M · `feature/t6-2-resilience` · CA: timeouts por requisição, cancelamento, shutdown gracioso, cap de concorrência.
- [ ] **T6.3 — Performance** · P · `feature/t6-3-perf` · CA: keep-alive, gzip, streaming de downloads, evitar clone de payload grande.

---

## 6. Fluxo de trabalho por task

1. `git switch develop && git pull`
2. `git switch -c feature/tX-Y-slug`
3. Implementar + testes + `cargo fmt` + `clippy`
4. Commits Conventional Commits (atômicos)
5. PR → `develop` (squash), CI verde, 1 review
6. Ao fechar o escopo: `git switch -c release/X.Y.Z develop` → bump em `Cargo.toml` + `CHANGELOG` → `-rc.N` → testes
7. Merge `--no-ff` em `master` → `git tag -a vX.Y.Z -m "..."` → push tag
8. Merge `master` de volta em `develop`; apagar `release/*`

## 7. Definition of Done (por task)

- [ ] Tool aparece em `tools/list` com schema válido e descrição.
- [ ] Endpoint/método/params conferidos contra `docs.taiga.io/api.html`.
- [ ] Teste unitário ou `wiremock` cobrindo sucesso + erro principal.
- [ ] `cargo fmt --check` + `cargo clippy -D warnings` + `cargo test` verdes.
- [ ] Entrada no `CHANGELOG.md` (via Conventional Commit).
- [ ] Sem bump de versão em branch de feature.

## 8. Definition of Done (por release)

- [ ] Todas as tasks do marco fechadas.
- [ ] Snapshot de paridade de tools atualizado.
- [ ] `CHANGELOG.md` gerado e revisado.
- [ ] Tag anotada `vX.Y.Z` em `master`.
- [ ] Binários publicados (a partir de `0.7.0`).
- [ ] `develop` sincronizado com `master`.

## 9. Riscos

| Risco | Mitigação |
|---|---|
| 69 tools inflam o contexto do cliente | `TAIGA_TOOLSET=core`, descrições curtas, nomes previsíveis |
| OCC exige `version` no update | instruções do servidor + mensagem de erro 409 orientada |
| `rmcp` 3.x recente | pinar `=3.13`, CI com MSRV |
| Attachments são multipart | helper único (`tools/attachments.rs`) |
| Divergência entre versões do Taiga | E2E opcional na instância alvo |
| Deletes irreversíveis | `TAIGA_ENABLE_DESTRUCTIVE=1` |
| Drift entre versão do crate e tag | bump só em `release/*`; `cargo-release` + tag no mesmo commit |

## 10. Instalação do plano no repositório

```bash
cd /home/bsilva/Projetos/particular/taiga-mcp
mkdir -p .opencode/plan
cp /home/bsilva/.opencode/plan/2026-12-10-taiga-mcp-rust-core.md .opencode/plan/
git switch -c develop
git add .opencode/plan
git commit -m "docs(plan): add rust core implementation plan"
```
