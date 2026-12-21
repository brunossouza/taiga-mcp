# Changelog

Formato baseado em [Keep a Changelog](https://keepachangelog.com/pt-BR/1.1.0/)
e versionamento [SemVer](https://semver.org/lang/pt-BR/).

## [4.0.0] - 2026-12-21

### Removido

- **Breaking:** aliases de tools com prefixo `taiga_` não são mais aceitos em
  `tools/call`. `TAIGA_DISABLED_TOOLS` também rejeita nomes com esse prefixo na
  inicialização; use os nomes canônicos, como `projects_delete`.

### Alterado

- Skill `taiga` detalha as regras de planejamento, responsáveis, tasks e Custom
  Fields nos fluxos de criação, início e conclusão de user stories.

## [3.1.2] - 2026-12-17

### Corrigido

- `projects_delete_tag` agora exige `TAIGA_ENABLE_DESTRUCTIVE=true`, usando a
  mesma guarda destrutiva das demais exclusões; descrição da tool, snapshot do
  catálogo e `docs/tools.md` atualizados.

## [3.1.1] - 2026-12-17

### Corrigido

- `TAIGA_MAX_RESPONSE_BYTES` agora é aplicado em `Content-Length` e durante o
  streaming do corpo, abortando respostas grandes ou comprimidas antes de
  bufferizar o payload inteiro.
- Uploads por `file_path` abrem o arquivo uma única vez, validam tipo regular e
  tamanho no descritor aberto e leem de forma limitada (symlinks são rejeitados e
  FIFOs não bloqueiam no Unix).
- Requisições HTTP com header `Origin` de navegador são rejeitadas pela validação
  de origem do transporte Streamable HTTP.
- Variáveis de ambiente não-UTF-8 são ignoradas em vez de encerrar por panic.

### Alterado

- `TAIGA_URL` com `http://` e credenciais/token passa a registrar aviso em
  stderr de que os segredos trafegam sem TLS.
- `TAIGA_ALLOWED_UPLOAD_DIRS` exige descendente estrito do diretório permitido.
- README, `SECURITY.md` e wiki documentam o endurecimento de respostas, uploads,
  transporte HTTP e uso de HTTPS.

### Documentação

- Skill `taiga` esclarece o tratamento de Custom Fields em user stories e tasks
  (definições, valores atuais, `version` e preservação de valores existentes) e
  o fluxo de criação de tasks após criar a user story.

## [3.1.0] - 2026-12-16

### Adicionado

- Valor `epic_status` em `TaxonomyResource`, habilitando `statuses_list`,
  `statuses_create`, `statuses_get`, `statuses_update`, `statuses_delete` e
  `statuses_bulk_update_order` para `/epic-statuses` (campo de bulk
  `bulk_epic_statuses`).

### Corrigido

- Parâmetro `watchers` nas tools de criação (`epics_create`,
  `userstories_create`, `tasks_create`, `issues_create`, `milestones_create` e
  `wiki_create`) agora é aplicado via `PATCH` após a criação, pois o Taiga
  ignora `watchers` no `POST`.

## [3.0.0] - 2026-12-15

### Alterado

- **Breaking:** as 189 tools agora são anunciadas sem o prefixo `taiga_`
  (`projects_list`, `userstories_create`, etc.). Os nomes antigos continuam
  aceitos temporariamente apenas como aliases em `tools/call`.

## [2.1.0] - 2026-12-14

### Alterado

- Descrições das tools e skill `taiga` esclarecem os contratos: envelope de
  listagens paginadas versus array puro (`all=true` ou sem metadados de paginação),
  `project` como id numérico nas tools normais e slug nos resolvers, uso de
  `*_get_by_ref` em vez de resolver + get, formato dos objetos retornados por
  `resolver_*`, refs de task separadas das de user story e parâmetro `text` de
  `search`.
- `docs/tools.md` e snapshot de assinaturas atualizados para as novas descrições.
- `README.md` e `docs/STABILITY.md` documentam explicitamente o formato das
  listagens não paginadas.

### Corrigido

- Erros 404 do endpoint `/resolver` passam a incluir orientação sobre o slug do
  projeto e a entidade/tool correta, em vez de devolver apenas o corpo vazio do Taiga.
- Testes de regressão para os formatos de resposta de listagem (paginada, sem
  metadados de paginação e `all=true`) e para a mensagem de 404 do resolver.

## [2.0.0] - 2026-12-14

### Adicionado

- Campo opcional `milestone_id` em `tasks_bulk_create` (exigido pelo
  endpoint de bulk atual do Taiga) e `move_to` em `statuses_delete`,
  enviado como query `moveTo`.
- Campos opcionais de ordenação (`milestone_id`, `after_userstory_id`,
  `before_userstory_id`) no reorder de backlog e `status_id`, `swimlane_id`,
  `after_userstory_id` e `before_userstory_id` no reorder de kanban.

### Alterado

- **Breaking:** `userstories_bulk_update_backlog_order`,
  `userstories_bulk_update_sprint_order` e
  `userstories_bulk_update_kanban_order` passam a receber
  `bulk_userstories` como lista de IDs (substituindo `bulk_stories` com
  `{us_id, order}`), alinhados à API do Taiga. Kanban exige `status_id` e sprint
  exige `milestone_id`; o reorder de sprint usa
  `/userstories/bulk_update_backlog_order`.
- **Breaking:** o campo `points` de `userstories_create` e
  `userstories_update` passa a mapear `role_id -> points_id` (inteiros),
  conforme o `RolePointsField` do Taiga.
- `project_import` envia o dump como arquivo multipart `dump.json` no
  campo `dump`, formato exigido pelo backend.
- Snapshot de assinaturas e `docs/tools.md` atualizados.

### Corrigido

- Criações e bulk creates (`*_create` e `*_bulk_create`) omitem
  campos opcionais não informados em vez de serializá-los como `null`, evitando
  erro HTTP 500 (`watchers`) e HTTP 400 (`us_order`, `taskboard_order`) no Taiga.
- `tasks_bulk_create` mapeia `user_story_id` para `us_id`.
- `epics_related_userstories_add` inclui o `epic` id no corpo.
- `statuses_delete` envia o parâmetro `moveTo`, obrigatório para remover
  itens de taxonomias.
- Testes de regressão para corpos exatos de criação, bulk, ordenação,
  taxonomias, épicos, importação e pontos de user story.

## [1.1.0] - 2026-12-14

### Adicionado

- Anotações MCP explícitas (`readOnlyHint`, `destructiveHint`, `idempotentHint` e
  `openWorldHint`) nas 189 tools, permitindo que hosts avisem sobre efeitos
  colaterais antes da execução.
- Teste de conformidade que invoca as 189 tools via stdio e valida método, path,
  query e corpo esperados no Taiga (`tests/tool_calls.rs`).
- `AGENTS.md` com instruções para sessões de agentes no repositório.

### Alterado

- `docs/STABILITY.md` passa a incluir as anotações MCP no contrato público.
- Snapshot de assinaturas e teste de conformidade stdio passam a exigir as quatro
  anotações em todas as tools.

## [1.0.4] - 2026-12-11

### Corrigido

- Atualizações parciais (`*_update`) passam a enviar somente os campos
  informados no `PATCH`. O Taiga trata `PATCH` como atualização parcial e retorna
  erro quando recebe `null` nos campos não alterados; antes, o MCP enviava `null`
  em todos os campos `Option` não preenchidos nas 13 chamadas de atualização.
- Testes de regressão validando o corpo exato dos `PATCH` de user story, task e wiki.

### Documentação

- Skill `taiga` descrevendo os fluxos `criar`, `puxar` e `concluir` sobre as tools
  `*`, com prévia e confirmação explícita antes de qualquer escrita.

## [1.0.3] - 2026-12-10

### CI

- Workflow de release dividido em `build` (matriz de 5 alvos, publica artefatos) e
  `publish` (job único que cria/atualiza a release, envia os 10 arquivos e decide o
  "Latest"). Elimina a criação concorrente da mesma release por 5 jobs.
- Publicação passou a usar `gh release` (CLI, sem action de terceiros), com
  `--clobber` para reruns idempotentes.
- `--verify-tag` garante que a release só é criada para a tag que disparou o run.

## [1.0.2] - 2026-12-10

### CI

- Workflow de release extrai as notas da seção correspondente do `CHANGELOG.md` e as
  publica no corpo da release (`body_path`), acabando com releases de corpo vazio.
- Actions atualizados para o runtime Node 24: `actions/checkout@v7`,
  `Swatinem/rust-cache@v2.9.3` e `softprops/action-gh-release@v3`.
- O marcador "Latest" passa a ser decidido por versão: apenas a maior versão estável
  recebe `--latest`, então empurrar várias tags de uma vez não elege mais uma versão
  antiga como a mais recente.
- Tags de pré-release (`-rc.`, `-beta.`, `-alpha.`) são publicadas como prerelease e
  nunca viram latest.
- Concorrência por tag no workflow de release.

## [1.0.1] - 2026-12-10

### Documentação

- README ganha seção de instalação via `mise` (`mise use -g github:brunossouza/taiga-mcp`
  e `mise use github:brunossouza/taiga-mcp`), validada contra o release 1.0.0.
- Instalação reorganizada em três caminhos: mise, cargo e binários pré-compilados.
- Nota sobre `minimum_release_age` ocultando releases recém-publicadas.

## [1.0.0] - 2026-12-10

Primeiro release estável. A superfície pública (nomes, descrições e JSON Schemas das
189 tools, variáveis de ambiente e flags) passa a ser contrato versionado por SemVer.

### Adicionado

- `docs/STABILITY.md`: o que é público, classificação de mudanças (MINOR x MAJOR),
  política de depreciação e mecanismos de verificação.
- `docs/tools.md`: referência das 189 tools gerada do catálogo, com teste de sincronia
  (`UPDATE_DOCS=1 cargo test --test docs`).
- `SECURITY.md`: modelo de segurança, recomendações de implantação e canal de reporte.
- Teste `tests/docs.rs` que falha quando a referência sai de sincronia com o catálogo.

### Congelado

- Nomes das 189 tools (`*`).
- JSON Schema de entrada de cada tool (campos, tipos, obrigatoriedade, enums).
- Formato de resposta: JSON puro; envelope `data`/`pagination` em listagens paginadas.
- Variáveis de ambiente e flags documentadas.

### Alterado

- `CONTRIBUTING.md` passa a descrever o fluxo SemVer pós-1.0 (breaking = MAJOR).
- README promove `docs/tools.md` a referência oficial e aponta para a política de
  estabilidade.

## [0.8.1] - 2026-12-10

### Alterado

- Empacotamento passa a ter Podman como alvo principal: `Containerfile` (symlink do
  `Dockerfile`), `compose.yaml` (compatível com `podman-compose`, `podman compose` e
  `docker compose`) e imagem sem tag versionada (`taiga-mcp:latest`).
- README documenta os fluxos com `podman build`, `podman run`, `podman compose` e
  `podman-compose`.

## [0.8.0] - 2026-12-10

### Adicionado

- Snapshot dourado das assinaturas das 189 tools (`tests/snapshots/tools.json`),
  com atualização explícita via `UPDATE_SNAPSHOTS=1`. Serve como contrato para o
  congelamento de assinaturas da 1.0.0.
- Teste de conformidade MCP executando o binário real via stdio (`tests/stdio.rs`):
  handshake, instruções do servidor, `tools/list` e erro de tool sem rede.
- Teste E2E opcional contra instância Taiga viva (`tests/e2e.rs`) e `scripts/e2e.sh`:
  projeto → user story (update com OCC) → task → issue → stats → search → cleanup.
- Seção de camadas de teste no README.

### Alterado

- `tokio` passa a habilitar `process` e `io-util` para os testes de processo.

## [0.7.0] - 2026-12-10

### Adicionado

- Transporte Streamable HTTP em `/mcp` (`--transport http --bind ...`), com sessões
  gerenciadas pelo `LocalSessionManager` do `rmcp`.
- Validação de `Host` (`--allowed-hosts` / `TAIGA_HTTP_ALLOWED_HOSTS`), limite de corpo
  (`--max-body-bytes` / `TAIGA_HTTP_MAX_BODY_BYTES`) e shutdown gracioso em
  SIGINT/SIGTERM.
- `Dockerfile` multi-stage com `cargo-chef`, imagem não-root e `docker-compose.yml`.
- Workflow de release publicando binários Linux (x86_64/aarch64), macOS (x86_64/aarch64)
  e Windows com checksums SHA-256.
- Testes de integração do transporte HTTP (initialize, sessão e `tools/list`) e de
  rejeição de `Host` forjado.

### Alterado

- `--transport` agora aceita `stdio` e `http` (antes só existia stdio).

## [0.6.0] - 2026-12-10

### Adicionado

- History e comentários (6 tools): histórico de user story/task/issue/wiki, criação de
  comentário com `version` (OCC), listagem de versões, edição, exclusão e restauração.
- Webhooks (9 tools): CRUD, envio de teste, logs de entrega, consulta e reenvio.
- Export/Import (2 tools): exportação de projeto e importação via `load_dump`.
- 9 novos testes de integração cobrindo history, comentários, webhooks e export/import.

### Alterado

- Conjunto exposto passa de 172 para 189 tools.
- `webhooks_delete` exige `TAIGA_ENABLE_DESTRUCTIVE`; comentários são reversíveis
  (exclusão/restauração) e exigem apenas escrita habilitada.

## [0.5.0] - 2026-12-10

### Adicionado

- Taxonomias (6 tools): CRUD + reordenação em lote para statuses de user story, de
  task e de issue, tipos de issue, prioridades, severidades e points, com enum
  `resource` e campo de lote específico por recurso.
- Custom attributes (7 tools): definições (CRUD) e valores (`values_get`,
  `values_update` com `version`) para epic, userstory, task e issue.
- Resolver (7 tools): projeto por slug, refs de user story/issue/task/epic, slugs de
  milestone e wiki.
- Search (1 tool) e Timeline (3 tools: usuário, perfil e projeto).
- 8 novos testes de integração cobrindo taxonomias, custom attributes, resolver,
  search e timeline.

### Alterado

- Conjunto exposto passa de 148 para 172 tools.

## [0.4.0] - 2026-12-10

### Adicionado

- Wiki (18 tools): páginas (CRUD, `by_slug`, watch/unwatch/watchers), navegação
  (`wiki-links` CRUD) e anexos (list + create/update/delete).
- Memberships (6 tools): list, invite, get, troca de papel, remoção e convite em lote.
- Roles (5 tools): CRUD com permissões, ordem e flag `computable`.
- Users (8 tools): list, get, `me`, stats, liked, voted, watched e contatos.
- 8 novos testes de integração cobrindo wiki, roles, memberships e users.

### Alterado

- Conjunto exposto passa de 111 para 148 tools.
- `wiki_update` exige `version` (OCC).
- `memberships_delete` é tratado como operação reversível (exige apenas
  `TAIGA_READ_ONLY` desligado); `roles_delete`, `wiki_delete` e `wiki_links_delete`
  exigem `TAIGA_ENABLE_DESTRUCTIVE`.

## [0.3.0] - 2026-12-10

### Adicionado

- Epics (23 tools): CRUD, `get_by_ref`, bulk create, `filters_data`, votos,
  watch/unwatch/watchers, anexos (list/get/create/update/delete).
- Relacionamento epic ↔ user story: `related_userstories_{list,add,remove,bulk_create}`.
- Milestones/sprints (9 tools): list (com filtro `closed`), create, get, update,
  delete, stats, watch/unwatch/watchers.
- Filtro por `project__slug` em epics.
- 8 novos testes de integração com `wiremock` (criação, conflito OCC, relação de
  user story, milestones, gate destrutivo).

### Alterado

- Conjunto exposto passa de 79 para 111 tools.

## [0.2.0] - 2026-12-10

### Adicionado

- Upload, edição e exclusão de anexos para user stories, tasks e issues
  (9 tools: `{userstories,tasks,issues}_attachment_{create,update,delete}`).
- Upload por `file_path` restrito a `TAIGA_ALLOWED_UPLOAD_DIRS` (proteção contra
  path traversal) ou por `content_base64`, inclusive com prefixo `data:` URI.
- Limite de tamanho (`TAIGA_MAX_UPLOAD_BYTES`), inferência de MIME por extensão e
  `filename` automático a partir do caminho.
- Exclusão de anexo respeita `TAIGA_ENABLE_DESTRUCTIVE`; criação/edição respeitam
  `TAIGA_READ_ONLY`.
- 13 novos testes (10 de integração com `wiremock`, 3 unitários de MIME/base64).

### Alterado

- Conjunto exposto passa de 70 para 79 tools (`EXTRA_TOOLS` agora inclui os 9 de anexos).

## [0.1.0] - 2026-12-10

### Adicionado

- Servidor MCP (`rmcp` 3.13) com transporte stdio e 70 tools.
- Conjunto de paridade com o servidor de referência (69 tools):
  - Projects: CRUD, slug, stats, tags, like/unlike, watch/unwatch, fans, watchers.
  - User stories: CRUD, `get_by_ref`, bulk create, ordenação (backlog/sprint/kanban),
    filtros, votos, watch, anexos (list/get).
  - Tasks: CRUD, `get_by_ref`, bulk create, filtros, votos, watch, anexos (list/get).
  - Issues: CRUD, `get_by_ref`, bulk create, filtros, votos, watch, anexos (list/get).
- Extra: `userstories_bulk_update_milestone`.
- Cliente HTTP com login, refresh automático em 401, single-flight de autenticação,
  retry em 429/5xx, `Retry-After`, backoff com jitter e semáforo de concorrência.
- Concorrência otimista: `version` obrigatório em updates; 409 vira erro acionável.
- Paginação via `x-pagination-*` e modo `all=true` com cap configurável.
- Filtros tipados + escape hatch `filters` para parâmetros `__`.
- Políticas `TAIGA_READ_ONLY` e `TAIGA_ENABLE_DESTRUCTIVE`.
- Configuração por ambiente com segredos mascarados em `Debug`.
- 32 testes (unitários, `wiremock`, paridade de tools) e CI (fmt, clippy, test, MSRV 1.88).
- Documentação: README, CONTRIBUTING (Git Flow + SemVer), `.env.example`.

### Notas

- Transporte HTTP (Streamable HTTP) será adicionado em release futura (MINOR).
- Upload/download de anexos e domínios restantes entram nos próximos MINORs.
