# taiga-mcp (Rust)

Servidor [MCP](https://modelcontextprotocol.io) para o [Taiga](https://taiga.io), escrito em Rust.
Expõe a API REST v1 do Taiga para agentes de IA gerenciarem projetos, user stories, tasks e issues.

**Idiomas:** Português (Brasil) · [English](https://github.com/brunossouza/taiga-mcp/wiki/en/Home)

Inspirado no servidor de referência [`illodev/taiga-mcp`](https://github.com/illodev/taiga-mcp),
com paridade de nomes de tools no conjunto principal.

## Estado atual — v4.0.0

- **189 tools** cobrindo projects, user stories, tasks, issues, epics, milestones, wiki,
  memberships, roles, users, statuses/taxonomias, custom attributes, resolver, search,
  timeline, history/comentários, webhooks, export/import e anexos.
- Dois transportes: **stdio** (padrão) e **Streamable HTTP** em `/mcp`.
- Hardening: validação de `Host` e `Origin`, limite de corpo, limite de resposta
  aplicado durante o streaming, uploads restritos a arquivos regulares em
  `TAIGA_ALLOWED_UPLOAD_DIRS`, shutdown gracioso (SIGINT/SIGTERM), timeout por
  requisição e semáforo de concorrência.
- **API estável**: nomes e schemas das tools são o contrato público a partir da 1.0.0
  (veja [docs/STABILITY.md](docs/STABILITY.md)).
- Os 69 tools de paridade principal mantêm a mesma cobertura do servidor de referência,
  com nomes canônicos sem o prefixo `taiga_`.
- Chamadas e `TAIGA_DISABLED_TOOLS` aceitam somente nomes de tools sem o prefixo
  `taiga_`; atualize configurações e clientes que usem nomes antigos.
- Statuses e custom attributes são consolidados em tools genéricas com enum
  (`statuses_*` e `custom_attributes_*`) em vez de dezenas de tools
  quase idênticas; taxonomias incluem `epic_status` (`/epic-statuses`).
- `watchers` nas tools de criação é aplicado via `PATCH` após o `POST`, pois o
  Taiga ignora o campo no create.
- Cliente HTTP com login/refresh de token, `Retry-After`, backoff, controle de concorrência e limite de resposta aplicado em streaming.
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
taiga-mcp --version   # taiga-mcp 4.0.0
```

Para fixar uma versão: `mise use -g github:brunossouza/taiga-mcp@4.0.0`.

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

### skill para agentes (opcional)

Instale a skill `taiga` (fluxos `criar`, `puxar` e `concluir`) no seu agente com:

```bash
npx skills add brunossouza/taiga-mcp --skill taiga
```

A skill fica em [`skills/taiga/SKILL.md`](skills/taiga/SKILL.md) e pressupõe o
servidor `taiga-mcp` configurado no cliente MCP.

## Configuração

Três variáveis são obrigatórias:

| Variável | Descrição |
| --- | --- |
| `TAIGA_URL` | URL da instância, ex.: `https://taiga.example.com` (com `http://` e credenciais/token, o servidor registra aviso em stderr) |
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
| `TAIGA_MAX_RESPONSE_BYTES` | `8388608` | Limite de corpo aplicado em `Content-Length` e durante o streaming (8 MiB) |
| `TAIGA_MAX_PAGINATION_PAGES` | `20` | Cap de páginas ao usar `all=true` |
| `TAIGA_TOOLSET` | `full` | `core` (69) ou `full` |
| `TAIGA_READ_ONLY` | `false` | Bloqueia qualquer escrita |
| `TAIGA_ENABLE_DESTRUCTIVE` | `false` | Habilita deletes |
| `TAIGA_DISABLED_TOOLS` | — | Nomes canônicos de tools separados por vírgula, sem `taiga_` |
| `TAIGA_LOG_LEVEL` | `info` | Filtro de log (stderr) |

Por exemplo, use `TAIGA_DISABLED_TOOLS=projects_delete,issues_delete` para
desabilitar essas duas tools. Nomes legados como `taiga_projects_delete` são
rejeitados na inicialização, em vez de serem ignorados silenciosamente. Nas
chamadas MCP, use `projects_list` em vez de `taiga_projects_list`.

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
requisições de navegador com header `Origin` são rejeitadas, o corpo é limitado e o
processo encerra graciosamente em SIGINT/SIGTERM.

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
| Projects | 18 | `projects_list`, `projects_create`, `projects_stats`, `projects_create_tag` |
| User stories | 19 (+1) | `userstories_list`, `userstories_bulk_update_backlog_order`, `userstories_update` |
| Tasks | 16 | `tasks_create`, `tasks_filters_data`, `tasks_watch` |
| Issues | 16 | `issues_create`, `issues_bulk_create`, `issues_voters` |
| Epics | 23 | `epics_create`, `epics_related_userstories_add`, `epics_filters_data` |
| Milestones | 9 | `milestones_create`, `milestones_stats`, `milestones_watch` |
| Wiki | 18 | `wiki_create`, `wiki_get_by_slug`, `wiki_links_create` |
| Memberships | 6 | `memberships_create`, `memberships_bulk_create`, `memberships_update` |
| Roles | 5 | `roles_create`, `roles_update`, `roles_delete` |
| Users | 8 | `users_me`, `users_stats`, `users_contacts` |
| Statuses/taxonomias | 6 | `statuses_list`, `statuses_bulk_update_order` (enum: `user_story_status`, `task_status`, `issue_status`, `epic_status`, `issue_type`, `priority`, `severity`, `points`) |
| Custom attributes | 7 | `custom_attributes_create`, `custom_attributes_values_update` (enum: epic, userstory, task, issue) |
| Resolver | 7 | `resolver_project`, `resolver_userstory`, `resolver_wiki` |
| Search / Timeline | 4 | `search`, `timeline_project` |
| History | 6 | `history_get`, `history_comment_create`, `history_comment_undelete` (enum: userstory, task, issue, wiki) |
| Webhooks | 9 | `webhooks_create`, `webhooks_test`, `webhooklogs_resend` |
| Export/Import | 2 | `project_export`, `project_import` |
| Anexos | 15 extras | `userstories_attachment_create`, `epics_attachment_update`, `wiki_attachment_delete` |

Referência completa, gerada do catálogo: [docs/tools.md](docs/tools.md).

Convenções:

- **Updates exigem `version`.** Chame `*_get`, envie o `version` retornado; em
  conflito (409) recarregue e repita.
- **Paginação:** `page`, `page_size`, `all`. Respostas paginadas vêm como
  `{"data": [...], "pagination": {...}}`; com `all=true` (ou quando o Taiga não
  envia metadados de paginação) a resposta é um array JSON puro — normalize com
  `Array.isArray(r) ? r : r.data` em scripts de Code Mode.
- **Filtros:** campos tipados + `filters` para qualquer filtro do Taiga
  (`{"status__is_closed": false, "assigned_to": 12}`).
- **Taxonomias:** as tools `statuses_*` aceitam `resource` como
  `user_story_status`, `task_status`, `issue_status`, `epic_status`,
  `issue_type`, `priority`, `severity` ou `points`.
- **Watchers na criação:** `watchers` em `*_create` é aplicado com um `PATCH`
  logo após o `POST`; se o `PATCH` falhar, o recurso já foi criado e o erro
  informa o id.
- **Escrita:** bloqueada com `TAIGA_READ_ONLY=true`; deletes exigem
  `TAIGA_ENABLE_DESTRUCTIVE=true`.
- **Anexos:** envie por `file_path` (arquivo regular dentro de `TAIGA_ALLOWED_UPLOAD_DIRS`;
  symlinks, diretórios e FIFOs são rejeitados) ou `content_base64` (+ `filename`).
  Limite em `TAIGA_MAX_UPLOAD_BYTES`; MIME inferido pela extensão quando
  `content_type` não é informado.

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
| Transporte HTTP (initialize, sessão, `Host` forjado e `Origin` de navegador) | `tests/http.rs` | não |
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

## Roadmap e histórico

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
| 1.1.0 | anotações MCP explícitas nas 189 tools e teste de conformidade das chamadas |
| 2.0.0 | payloads alinhados à API do Taiga (bulk reorder, points por role, import multipart, campos opcionais omitidos) |
| 2.1.0 | contratos das tools esclarecidos e orientação em erros 404 do resolver |
| 3.0.0 | nomes canônicos sem prefixo `taiga_` (breaking) |
| 3.1.0 | suporte a `epic_status` em `TaxonomyResource` e aplicação de `watchers` via PATCH na criação |
| 3.1.1 | hardening de segurança: limite de resposta em streaming, uploads sem TOCTOU/FIFO, validação de `Origin`, aviso de `http://` e env não-UTF-8 tolerado |
| 3.1.2 | guarda destrutiva para `projects_delete_tag` |
| 4.0.0 | remoção dos aliases de tools com prefixo `taiga_` (breaking) e atualização dos fluxos da skill |

Histórico completo em [CHANGELOG.md](CHANGELOG.md) e na página
[Changelog da wiki](https://github.com/brunossouza/taiga-mcp/wiki/Changelog).

> O servidor de referência expõe ~227 tools porque gera 42 tools de statuses e 28 de
> custom attributes em loop. Aqui os mesmos domínios são atendidos por 13 tools
> genéricas, reduzindo o consumo de contexto sem perder cobertura.

## Licença

MIT — veja [LICENSE](LICENSE).
