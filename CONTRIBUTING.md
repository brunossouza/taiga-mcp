# Contribuindo

## Fluxo de branches (Git Flow)

| Branch | Origem | Destino | Uso |
| --- | --- | --- | --- |
| `master` | — | — | produção; só recebe `release/*` e `hotfix/*`; todo merge recebe tag |
| `develop` | `master` | — | integração; base de todas as features |
| `feature/<id>-<slug>` | `develop` | `develop` | nova funcionalidade |
| `release/<X.Y.Z>` | `develop` | `master` + `develop` | estabilização e bump de versão |
| `hotfix/<X.Y.Z>` | `master` | `master` + `develop` | correção urgente |

Regras:

- Merges em `develop` e `master` usam `--no-ff`.
- Após a tag em `master`, `master` é mergeado de volta em `develop`.
- Nunca commitar direto em `master`/`develop`; abra PR.
- Branch de feature nunca altera a versão do crate.

## Commits

[Conventional Commits](https://www.conventionalcommits.org/):

```
<tipo>(<escopo>): <descrição>
```

Tipos: `feat`, `fix`, `docs`, `test`, `refactor`, `perf`, `build`, `ci`, `chore`.
Escopos: `config`, `client`, `auth`, `mcp`, `projects`, `userstories`, `tasks`, `issues`, `docs`, `ci`.

## Versionamento (SemVer)

Série `0.x` até o congelamento da API de tools:

| Mudança | Bump |
| --- | --- |
| novo domínio de tools / nova tool | MINOR |
| correção de path, parâmetro ou mensagem de erro | PATCH |
| renomear/remover tool, mudar assinatura ou default | MAJOR |
| refactor, testes, CI, docs (sem efeito externo) | nenhum |

O bump acontece **apenas** em `release/*` ou `hotfix/*`: editar `version` no
`Cargo.toml`, atualizar o `CHANGELOG.md`, commitar, mergear em `master` e criar
a tag anotada `vX.Y.Z`. Pré-releases usam `vX.Y.Z-rc.N`.

## Qualidade

Antes de abrir PR:

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

## Definition of Done (task de tool)

- [ ] Tool aparece em `tools/list` com schema válido e descrição.
- [ ] Endpoint, método e parâmetros conferidos contra <https://docs.taiga.io/api.html>.
- [ ] Teste cobrindo sucesso e erro principal.
- [ ] fmt, clippy e test verdes.
