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

## Proteção de branches

`master` e `develop` estão protegidos: exigem pull request e os status checks
`quality` e `msrv` verdes, sem force push e sem deleção.

- PR de `feature/*` entra por **squash**.
- Merge de `release/*` e `hotfix/*` é feito pelo mantenedor com `--no-ff`
  (admin bypass), seguido da tag anotada.

## Commits

[Conventional Commits](https://www.conventionalcommits.org/):

```
<tipo>(<escopo>): <descrição>
```

Tipos: `feat`, `fix`, `docs`, `test`, `refactor`, `perf`, `build`, `ci`, `chore`.
Escopos: `config`, `client`, `auth`, `mcp`, `projects`, `userstories`, `tasks`, `issues`, `docs`, `ci`.

## Versionamento (SemVer)

A partir da **1.0.0** o contrato público está congelado — veja
[`docs/STABILITY.md`](docs/STABILITY.md) para a definição completa.

| Mudança | Bump |
| --- | --- |
| nova tool, novo campo opcional, novo valor de enum, novo env/flag opcional | MINOR |
| correção de comportamento sem mudar contrato, correção de segurança | PATCH |
| renomear/remover tool, campo obrigatório novo, mudança de tipo/default observável | MAJOR |
| refactor, testes, CI, docs (sem efeito externo) | nenhum |

Regras do fluxo:

- O bump acontece **apenas** em `release/*` ou `hotfix/*`: editar `version` no
  `Cargo.toml`, atualizar o `CHANGELOG.md`, commitar, mergear em `master` e criar
  a tag anotada `vX.Y.Z`. Pré-releases usam `vX.Y.Z-rc.N`.
- Mudanças de contrato exigem atualizar os artefatos no mesmo PR:

  ```bash
  UPDATE_SNAPSHOTS=1 cargo test --test schema
  UPDATE_DOCS=1 cargo test --test docs
  ```

  O CI falha se `tests/snapshots/tools.json` ou `docs/tools.md` ficarem defasados.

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
