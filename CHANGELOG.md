# Changelog

Formato baseado em [Keep a Changelog](https://keepachangelog.com/pt-BR/1.1.0/)
e versionamento [SemVer](https://semver.org/lang/pt-BR/).

## [0.1.0] - 2026-12-10

### Adicionado

- Servidor MCP (`rmcp` 3.13) com transporte stdio e 70 tools.
- Conjunto de paridade com o servidor de referência (69 tools):
  - Projects: CRUD, slug, stats, tags, like/unlike, watch/unwatch, fans, watchers.
  - User stories: CRUD, `get_by_ref`, bulk create, ordenação (backlog/sprint/kanban),
    filtros, votos, watch, anexos (list/get).
  - Tasks: CRUD, `get_by_ref`, bulk create, filtros, votos, watch, anexos (list/get).
  - Issues: CRUD, `get_by_ref`, bulk create, filtros, votos, watch, anexos (list/get).
- Extra: `taiga_userstories_bulk_update_milestone`.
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
