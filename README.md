# taiga-mcp (Rust)

Servidor [MCP](https://modelcontextprotocol.io) para o [Taiga](https://taiga.io), escrito em Rust.
Expõe a API REST v1 do Taiga para agentes de IA gerenciarem projetos, user stories, tasks e issues.

Inspirado no servidor de referência [`illodev/taiga-mcp`](https://github.com/illodev/taiga-mcp),
com paridade de nomes de tools no conjunto principal.

## Estado atual — v1.0.0

- **189 tools** cobrindo projects, user stories, tasks, issues, epics, milestones, wiki,
  memberships, roles, users, statuses/taxonomias, custom attributes, resolver, search,
  timeline, history/comentários, webhooks, export/import e anexos.
- Dois transportes: **stdio** (padrão) e **Streamable HTTP** em `/mcp`.
- Hardening: validação de `Host`, limite de corpo, shutdown gracioso (SIGINT/SIGTERM),
  timeout por requisição e semáforo de concorrência.
- **API estável**: nomes e schemas das tools são o contrato público a partir da 1.0.0
  (veja [docs/STABILITY.md](docs/STABILITY.md)).
- Os 69 tools de paridade principal mantêm os mesmos nomes do servidor de referência.
- Statuses e custom attributes são consolidados em tools genéricas com enum
  (`taiga_statuses_*` e `taiga_custom_attributes_*`) em vez de dezenas de tools
  quase idênticas.
- Cliente HTTP com login/refresh de token, `Retry-After`, backoff, controle de concorrência e limite de resposta.
- Concorrência otimista (OCC): updates exigem `version`; conflitos retornam mensagem acionável.
- Paginação com `page`/`page_size`/`all` e envelope com metadados `x-pagination-*`.
- Política de segurança: `TAIGA_READ_ONLY` e `TAIGA_ENABLE_DESTRUCTIVE`.
- Transporte stdio.

## Instalação

### via mise (recomendado)

```bash
# global: fica disponível em qualquer diretório
mise use -g github:brunossouza/taiga-mcp

# por projeto: grava/atualiza o .mise.toml do diretório atual
mise use github:brunossouza/taiga-mcp
```

O mise baixa o binário do GitHub Releases correspondente à sua plataforma
(Linux e macOS em x86_64/aarch64, Windows em x86_64) e o coloca no `PATH`:

```bash
taiga-mcp --version   # taiga-mcp 1.0.0
```

Para fixar uma versão: `mise use -g github:brunossouza/taiga-mcp@1.0.0`.

> Se você usa `minimum_release_age` (cooldown de releases novas), a versão recém-publicada
> pode ficar oculta até passar o período. Libere pontualmente com
> `MISE_MINIMUM_RELEASE_AGE=0 mise use -g github:brunossouza/taiga-mcp`.

### via cargo

```bash
cargo install --path .
# ou, direto do repositório
cargo install --git https://github.com/brunossouza/taiga-mcp
# ou
cargo build --release   # binário em target/release/taiga-mcp
```

Requisito de compilação: Rust 1.88+ (edition 2024).

### binários pré-compilados

Linux (x86_64/aarch64), macOS (x86_64/aarch64) e Windows (x86_64) em
[Releases](https://github.com/brunossouza/taiga-mcp/releases), com checksums SHA-256.

## Configuração

Três variáveis são obrigatórias:

| Variável | Descrição |
| --- | --- |
| `TAIGA_URL` | URL da instância, ex.: `https://taiga.example.com` |
| `TAIGA_USERNAME` | Usuário |
| `TAIGA_PASSWORD` | Senha |

Opcionais:

| Variável | Default | Descrição |
| --- | --- | --- |
| `TAIGA_API_TOKEN` | — | Token pré-emitido; tem prioridade sobre usuário/senha |
| `TAIGA_TOKEN_TYPE` | `bearer` | `bearer` ou `application` |
| `TAIGA_LANGUAGE` | — | `Accept-Language` (ex.: `pt`) |
| `TAIGA_TIMEOUT` | `60` | Timeout por requisição (s) |
| `TAIGA_PAGE_SIZE` | `50` | Itens por página |
| `TAIGA_MAX_RETRIES` | `2` | Tentativas em 429/5xx |
| `TAIGA_CONCURRENCY` | `8` | Requisições simultâneas |
| `TAIGA_MAX_RESPONSE_BYTES` | `8388608` | Limite de corpo (8 MiB) |
| `TAIGA_MAX_PAGINATION_PAGES` | `20` | Cap de páginas ao usar `all=true` |
| `TAIGA_TOOLSET` | `full` | `core` (69) ou `full` |
| `TAIGA_READ_ONLY` | `false` | Bloqueia qualquer escrita |
| `TAIGA_ENABLE_DESTRUCTIVE` | `false` | Habilita deletes |
| `TAIGA_DISABLED_TOOLS` | — | Lista separada por vírgula |
| `TAIGA_LOG_LEVEL` | `info` | Filtro de log (stderr) |

## Uso com clientes MCP

```json
{
  "mcpServers": {
    "taiga": {
      "command": "taiga-mcp",
      "env": {
        "TAIGA_URL": "https://taiga.example.com",
        "TAIGA_USERNAME": "your-user",
        "TAIGA_PASSWORD": "your-pass"
      }
    }
  }
}
```

O servidor fala JSON-RPC por stdin/stdout; logs vão para stderr.

## Transportes

### stdio (padrão)

```bash
taiga-mcp
```

### Streamable HTTP

```bash
taiga-mcp --transport http --bind 0.0.0.0:8080
# endpoint MCP: http://localhost:8080/mcp
```

| Flag | Env | Default | Descrição |
| --- | --- | --- | --- |
| `--bind` | — | `127.0.0.1:8080` | endereço de escuta |
| `--allowed-hosts` | `TAIGA_HTTP_ALLOWED_HOSTS` | loopback + host do bind | hosts aceitos no header `Host` |
| `--max-body-bytes` | `TAIGA_HTTP_MAX_BODY_BYTES` | `8388608` | limite de corpo por requisição |

Proteções: requisições com `Host` fora da allowlist são rejeitadas (anti DNS rebinding),
o corpo é limitado e o processo encerra graciosamente em SIGINT/SIGTERM.

## Contêiner (Podman e Docker)

O `Dockerfile` é compatível com Podman; há também um `Containerfile` (symlink) para
quem usa a convenção do Podman. O `compose.yaml` funciona com `podman-compose`,
`podman compose` e `docker compose`.

### Podman

```bash
cp .env.example .env   # preencha TAIGA_URL, TAIGA_USERNAME e TAIGA_PASSWORD

podman build -t taiga-mcp:latest .
podman run --rm -p 8080:8080 --env-file .env taiga-mcp:latest
# endpoint: http://localhost:8080/mcp
```

Ou com compose (plugin ou standalone):

```bash
podman compose up --build -d     # plugin podman compose
podman-compose up --build -d     # binário podman-compose
podman-compose logs -f taiga-mcp
```

### Docker

```bash
docker compose up --build -d
```

A imagem roda como usuário não-root (`uid 10001`) e usa o transporte HTTP por padrão.
Ao expor fora do host, ajuste `TAIGA_HTTP_ALLOWED_HOSTS` com o hostname público e
publique a porta apenas na interface desejada (ex.: `-p 127.0.0.1:8080:8080`).

## Tools

| Domínio | Tools | Exemplos |
| --- | --- | --- |
| Projects | 18 | `taiga_projects_list`, `taiga_projects_create`, `taiga_projects_stats`, `taiga_projects_create_tag` |
| User stories | 19 (+1) | `taiga_userstories_list`, `taiga_userstories_bulk_update_backlog_order`, `taiga_userstories_update` |
| Tasks | 16 | `taiga_tasks_create`, `taiga_tasks_filters_data`, `taiga_tasks_watch` |
| Issues | 16 | `taiga_issues_create`, `taiga_issues_bulk_create`, `taiga_issues_voters` |
| Epics | 23 | `taiga_epics_create`, `taiga_epics_related_userstories_add`, `taiga_epics_filters_data` |
| Milestones | 9 | `taiga_milestones_create`, `taiga_milestones_stats`, `taiga_milestones_watch` |
| Wiki | 18 | `taiga_wiki_create`, `taiga_wiki_get_by_slug`, `taiga_wiki_links_create` |
| Memberships | 6 | `taiga_memberships_create`, `taiga_memberships_bulk_create`, `taiga_memberships_update` |
| Roles | 5 | `taiga_roles_create`, `taiga_roles_update`, `taiga_roles_delete` |
| Users | 8 | `taiga_users_me`, `taiga_users_stats`, `taiga_users_contacts` |
| Statuses/taxonomias | 6 | `taiga_statuses_list`, `taiga_statuses_bulk_update_order` (enum: statuses, tipos, prioridades, severidades, points) |
| Custom attributes | 7 | `taiga_custom_attributes_create`, `taiga_custom_attributes_values_update` (enum: epic, userstory, task, issue) |
| Resolver | 7 | `taiga_resolver_project`, `taiga_resolver_userstory`, `taiga_resolver_wiki` |
| Search / Timeline | 4 | `taiga_search`, `taiga_timeline_project` |
| History | 6 | `taiga_history_get`, `taiga_history_comment_create`, `taiga_history_comment_undelete` (enum: userstory, task, issue, wiki) |
| Webhooks | 9 | `taiga_webhooks_create`, `taiga_webhooks_test`, `taiga_webhooklogs_resend` |
| Export/Import | 2 | `taiga_project_export`, `taiga_project_import` |
| Anexos | 15 extras | `taiga_userstories_attachment_create`, `taiga_epics_attachment_update`, `taiga_wiki_attachment_delete` |

Referência completa, gerada do catálogo: [docs/tools.md](docs/tools.md).

Convenções:

- **Updates exigem `version`.** Chame `taiga_*_get`, envie o `version` retornado; em
  conflito (409) recarregue e repita.
- **Paginação:** `page`, `page_size`, `all`. Respostas paginadas vêm como
  `{"data": [...], "pagination": {...}}`; com `all=true` (ou quando o Taiga não
  envia metadados de paginação) a resposta é um array JSON puro — normalize com
  `Array.isArray(r) ? r : r.data` em scripts de Code Mode.
- **Filtros:** campos tipados + `filters` para qualquer filtro do Taiga
  (`{"status__is_closed": false, "assigned_to": 12}`).
- **Escrita:** bloqueada com `TAIGA_READ_ONLY=true`; deletes exigem
  `TAIGA_ENABLE_DESTRUCTIVE=true`.
- **Anexos:** envie por `file_path` (dentro de `TAIGA_ALLOWED_UPLOAD_DIRS`) ou
  `content_base64` (+ `filename`). Limite em `TAIGA_MAX_UPLOAD_BYTES`; MIME inferido
  pela extensão quando `content_type` não é informado.

## Desenvolvimento

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

### Camadas de teste

| Camada | Arquivo | Precisa de Taiga? |
| --- | --- | --- |
| Unidades (config, erros, MIME, política) | `src/**` | não |
| Cliente HTTP (`wiremock`, auth/retry/OCC/paginação) | `tests/client.rs` | não |
| Tools por domínio (`wiremock`) | `tests/{tools,attachments,epics,collab,taxonomy,ops}.rs` | não |
| Transporte HTTP (initialize, sessão, `Host` forjado) | `tests/http.rs` | não |
| Conformidade MCP via binário stdio | `tests/stdio.rs` | não |
| **Snapshot das 189 assinaturas de tools** | `tests/schema.rs` + `tests/snapshots/tools.json` | não |
| E2E opcional | `tests/e2e.rs` | **sim** |

O snapshot em `tests/snapshots/tools.json` congela nomes, descrições e JSON Schemas.
Qualquer mudança intencional deve ser confirmada com:

```bash
UPDATE_SNAPSHOTS=1 cargo test --test schema
```

E2E contra uma instância real:

```bash
TAIGA_E2E_URL=https://taiga.example.com \
TAIGA_E2E_USERNAME=user TAIGA_E2E_PASSWORD=secret \
  ./scripts/e2e.sh
```

O teste cria um projeto temporário, user story (com update via OCC), task, issue,
consulta stats e busca, e remove o projeto no final.

## Roadmap

| Versão | Escopo |
| --- | --- |
| 0.1.0 | fundação, cliente HTTP, núcleo MCP, 69 tools de paridade |
| 0.2.0 | anexos: upload (arquivo sandbox/base64), edição e exclusão |
| 0.3.0 | epics (CRUD, relacionamento com user stories, anexos) e milestones |
| 0.4.0 | wiki (páginas, links, anexos), memberships, roles e users |
| 0.5.0 | statuses/taxonomias, custom attributes, resolver, search e timeline |
| 0.6.0 | history/comentários, webhooks e export/import |
| 0.7.0 | transporte Streamable HTTP, container, release de binários e hardening |
| 0.8.0 | snapshot de assinaturas, conformidade MCP e E2E opcional |
| 0.8.1 | empacotamento Podman (`Containerfile`, `compose.yaml`) |
| 1.0.0 | contrato público congelado (nomes + schemas) e política de estabilidade |

> O servidor de referência expõe ~227 tools porque gera 42 tools de statuses e 28 de
> custom attributes em loop. Aqui os mesmos domínios são atendidos por 13 tools
> genéricas, reduzindo o consumo de contexto sem perder cobertura.

Detalhes em [`.opencode/plan/`](.opencode/plan).

## Licença

MIT — veja [LICENSE](LICENSE).
