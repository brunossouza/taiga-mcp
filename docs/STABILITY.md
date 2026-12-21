# Contrato de estabilidade (1.0.0)

A partir da **1.0.0**, a superfície pública do `taiga-mcp` é estável e segue
[SemVer](https://semver.org/lang/pt-BR/).

## O que é público

1. **Nome das tools** (`<domain>_<action>`).
2. **JSON Schema de entrada** de cada tool: nomes de campos, tipos, obrigatoriedade,
   enums e descrições.
3. **Descrição e instruções do servidor**, na medida em que afetam a escolha da tool
   pelo agente.
4. **Variáveis de ambiente** documentadas no `README` e `.env.example`.
5. **Flags de CLI** documentadas.
6. **Formato de resposta**: JSON puro em sucesso; envelope
   `{"data": [...], "pagination": {...}}` quando a listagem é paginada; listagens
   com `all=true` ou sem metadados de paginação retornam um array JSON puro; erro de
   tool com `isError: true` e mensagem textual.
7. **Anotações MCP** de cada tool: `readOnlyHint`, `destructiveHint`,
   `idempotentHint` e `openWorldHint`, todos explícitos no catálogo.

As anotações descrevem os possíveis efeitos das tools, não garantias de
autorização. Uma atualização ou remoção pode ser marcada como destrutiva mesmo
quando não exige `TAIGA_ENABLE_DESTRUCTIVE`. Chamadas que podem criar trabalhos
ou notificações são classificadas de forma conservadora; `openWorldHint` é
verdadeiro porque as tools interagem com o Taiga ou outros serviços externos.
O teste e o reenvio de webhooks são potencialmente destrutivos porque seus
destinatários externos podem executar ações arbitrárias. Escritas não são
declaradas idempotentes sem garantia sobre os efeitos da API e seus eventos.
As políticas `TAIGA_READ_ONLY` e `TAIGA_ENABLE_DESTRUCTIVE` continuam independentes
dos hints.

Os nomes legados com prefixo `taiga_` não são aceitos em `tools/call` nem em
`TAIGA_DISABLED_TOOLS`. Uma configuração com nomes legados é rejeitada na
inicialização; clientes e configurações devem usar os nomes canônicos sem prefixo.
Por exemplo, use `projects_list` em chamadas MCP e `projects_delete` em
`TAIGA_DISABLED_TOOLS`, em vez de `taiga_projects_list` e
`taiga_projects_delete`. Essa remoção é incompatível e está registrada como
mudança não lançada no changelog.

## Como as mudanças são classificadas

| Mudança | Bump |
| --- | --- |
| Adicionar tool nova | MINOR |
| Adicionar campo **opcional** a uma tool existente | MINOR |
| Adicionar valor a um enum de entrada | MINOR (documentar) |
| Adicionar variável de ambiente opcional | MINOR |
| Adicionar nova flag de CLI | MINOR |
| Correção de comportamento que não muda contrato (bug de path, mensagem, retry) | PATCH |
| Correção de segurança | PATCH |
| Renomear ou remover tool | **MAJOR** |
| Adicionar campo **obrigatório** (sem default) | **MAJOR** |
| Remover campo, mudar tipo, tornar campo opcional em obrigatório | **MAJOR** |
| Mudar significado de um campo ou o default de forma observável | **MAJOR** |
| Mudar formato de resposta de listagem | **MAJOR** |

## Depreciação

- Uma tool ou campo só é removido em um MAJOR.
- Antes disso, o item é marcado como depreciado na descrição (por exemplo,
  `Deprecated: use x`), por no mínimo um MINOR completo.
- Remoções aparecem destacadas no `CHANGELOG.md`.

## Como o contrato é verificado

| Mecanismo | Arquivo |
| --- | --- |
| Snapshot dourado dos nomes, descrições, schemas e anotações das 189 tools | `tests/snapshots/tools.json` + `tests/schema.rs` |
| Referência legível gerada do catálogo | `docs/tools.md` + `tests/docs.rs` |
| Conformidade do binário via stdio (`initialize`, `tools/list`, erro de tool) | `tests/stdio.rs` |
| Conformidade do transporte HTTP (`initialize`, sessão, `Host` inválido) | `tests/http.rs` |
| Paridade do conjunto principal com o servidor de referência | `tests/tools.rs` (`CORE_TOOLS`) |

Qualquer alteração intencional exige atualizar os artefatos de contrato no mesmo PR:

```bash
UPDATE_SNAPSHOTS=1 cargo test --test schema
UPDATE_DOCS=1 cargo test --test docs
```

O CI falha se o snapshot ou a referência estiverem desatualizados, então uma mudança
de contrato não passa sem revisão explícita.

## Política de suporte

- Versão atual: a última tag `vX.Y.Z` em `master`.
- Correções de segurança: aplicadas no último MINOR de cada série suportada, a
  critério do mantenedor.
- MSRV: Rust 1.88 (declarado em `Cargo.toml` e verificado no CI).
