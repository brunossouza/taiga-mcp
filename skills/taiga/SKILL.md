---
name: taiga
description: Trabalha com projetos Taiga — cria user stories e tasks a partir de um plano (uma US por projeto relacionado quando o workspace tem vários projetos), inicia uma US por referência e atualiza o trabalho ao concluir. Use quando o usuário mencionar Taiga, uma US/task por referência, sprint ou pedir para registrar/concluir trabalho.
argument-hint: "criar <plano|arquivo> [projeto(s)] | puxar <#ref> [projeto] | concluir <#ref> [projeto]"
---

# Skill Taiga — fluxo de trabalho com Taiga

Argumentos recebidos: `$ARGUMENTS`

Subcomandos:
- `criar [texto | caminho de arquivo] [projeto]` — transforma um plano/spec em uma user story e tasks por projeto relacionado; associa a uma sprint quando isso fizer parte do pedido ou do fluxo do projeto.
- `puxar <#ref> [projeto]` — lê uma user story e inicia sua implementação.
- `concluir <#ref> [projeto]` — prepara a atualização de status, comentário e campos de conclusão aplicáveis.

Sem subcomando, pergunte qual fluxo o usuário quer.

## 1. Resolver o projeto e os dados atuais

### 1.1 Vários projetos no workspace

Quando a pasta de trabalho contiver mais de um projeto local (por exemplo, backend, frontend e projetos satélites):

1. Descubra os projetos Taiga candidatos com `projects_list` (use `all=true` quando precisar de todos) e relacione as pastas locais aos projetos Taiga por nome/slug. Se o vínculo não for inequívoco ou não houver correspondência, pergunte ao usuário; não presuma o mapeamento pelo nome da pasta nem presuma slugs/IDs. Informe um projeto local sem projeto Taiga correspondente em vez de descartá-lo silenciosamente.
2. Selecione apenas os projetos relacionados à demanda, com base no escopo do pedido ou em evidências do plano (pastas, serviços, componentes, APIs). Se não estiver claro quais projetos são afetados, pergunte antes de montar a prévia.
3. Se o usuário indicar um único projeto explicitamente, limite a criação a ele, salvo se o pedido disser que a demanda abrange os projetos relacionados.
4. Trate cada projeto de forma independente: resolva `id`, `slug`, statuses, pontos, papéis, tags, sprints, épicos, campos personalizados e convenções de título segundo as taxonomias e o contexto daquele projeto. Nunca reutilize IDs ou valores vistos em outro projeto.

### 1.2 Dados do projeto

1. Use o projeto explicitamente indicado no pedido ou estabelecido com clareza no contexto atual.
2. Se houver apenas um candidato inequívoco, resolva-o com `resolver_project(project=<slug>)` ou consulte-o por `projects_list` / `projects_get_by_slug`. Se houver mais de um candidato ou nenhum, pergunte qual projeto usar antes de ler ou alterar itens.
3. Use o `id` e o `slug` retornados pelo MCP; nunca presuma IDs, URLs, sprint, statuses, pontos, papéis, tags ou campos personalizados.
4. Obtenha a identidade do usuário autenticado com `users_me` quando precisar atribuir trabalho.
5. Descubra as opções específicas do projeto conforme necessário:
   - sprints: `milestones_list(project=<project_id>, closed=false)`;
   - statuses de user story e task: `statuses_list(resource="user_story_status"|"task_status", project=<project_id>)`;
   - pontos: `statuses_list(resource="points", project=<project_id>)`;
   - papéis: `roles_list(project=<project_id>)`;
   - atributos personalizados: `custom_attributes_list(entity="userstory"|"task", project=<project_id>)`, conforme os itens envolvidos.

Para listagens, use `all=true` apenas quando precisar de todos os resultados; caso contrário, siga a paginação (`page`, `page_size`) e filtre pelo projeto/entidade. Não suponha suporte a shell ou a `jq` para processar respostas de tools.

## 2. Sprint e convenções do projeto

- Se o pedido ou o fluxo do projeto exigir a sprint atual, selecione a única sprint aberta que contenha a data atual. Se houver várias candidatas ou nenhuma seleção clara, pergunte; não crie nem escolha uma sprint arbitrariamente.
- Reutilize tags e convenções de título que já sejam evidentes no projeto ou tenham sido informadas pelo usuário. Não imponha formato de título, tag de sprint ou tag nova sem essa evidência.
- Use os status e IDs retornados pelas taxonomias do projeto, identificando o status pelo nome e pelas propriedades (por exemplo, se é fechado). Não reutilize IDs vistos em outro projeto.
- Em criações multi-projeto, resolva sprint, tags e convenções de título separadamente para cada projeto; uma escolha em um projeto não vale para os demais.
- Ao informar links, prefira as URLs devolvidas pelo MCP. Não monte URLs com domínio ou caminho presumidos.

## 3. Conteúdo

Escreva títulos curtos e específicos na linguagem e convenção do projeto.

Quando uma user story pedir uma descrição estruturada, use linguagem de negócio e adapte este formato ao contexto:

```
**COMO** <ator>
**QUERO** <capacidade>
**PARA** <benefício>

## Objetivo
<resultado pretendido>

## Expectativa
- <resultado esperado>

## Critérios de aceite
- [ ] <condição verificável>
```

Inclua seções adicionais apenas quando houver conteúdo no pedido. Mantenha tasks objetivas e diretamente ligadas à user story. Em demanda multi-projeto, adapte a descrição e os critérios de aceite ao escopo de cada projeto, mantendo o contexto comum e sem copiar tasks de um projeto para outro.

## 4. Fluxo `criar`

1. Leia o plano do argumento, arquivo indicado ou conversa atual.
2. Identifique os projetos relacionados à demanda (§1.1), o usuário autenticado e, para cada projeto, se aplicável, a sprint e um épico aberto relacionado (`epics_list(project=<project_id>)`). Só associe um épico após o usuário confirmar.
3. Para cada projeto relacionado, consulte os statuses e prepare uma user story própria em estado inicial adequado, com descrição adaptada ao escopo daquele projeto e tasks específicas dele. Não presuma que um status chamado `New` ou um ID específico exista.
4. Mostre a prévia consolidada, agrupada por projeto, incluindo o mapeamento pasta local → projeto Taiga e a relação entre as US que serão criadas. Para cada projeto, exiba projeto, título, descrição, sprint, tags, épico candidato, responsável, status e tasks.
5. Peça uma única confirmação explícita consolidada antes de gravar qualquer dado. Se o usuário confirmar apenas parte dos projetos, crie somente essa parte e não grave os demais.
6. Depois do OK, crie as user stories e todas as tasks mostradas na prévia, projeto por projeto; não encerre o fluxo após criar apenas as user stories. Para cada projeto:
   - crie a user story com `userstories_create` (project, subject e os campos escolhidos, como description, status, milestone, assigned_to e tags);
   - associe o épico confirmado com `epics_related_userstories_add`;
   - crie cada task da prévia com `tasks_create` (project, subject, user_story=<id da user story criada> e os campos escolhidos, como milestone, status e assigned_to);
   - se a criação da user story de um projeto falhar, não tente criar as tasks desse projeto e continue os demais projetos. Informe quais itens foram criados e quais falharam; não repita criações bem-sucedidas.
7. Informe refs e links devolvidos, agrupados por projeto, e qualquer falha parcial. Não repita uma criação bem-sucedida só porque uma etapa posterior falhou.

## 5. Fluxo `puxar <#ref>`

1. Resolva o projeto antes de usar a referência; em workspace com vários projetos, refs podem colidir entre projetos, então exija projeto explícito ou pergunte qual projeto usar antes de ler ou alterar. Converta `#ref` para o número esperado pela tool.
2. Leia a user story com `userstories_get_by_ref(project=<project_id>, ref=<ref>)` e as tasks com `tasks_list(project=<project_id>, user_story=<user_story_id>)`.
3. Se precisar dos comentários/histórico, use `history_get(entity="userstory", id=<user_story_id>)`.
4. Resuma objetivo, expectativa, critérios de aceite, tasks e seus statuses, épico e responsável.
5. Consulte os statuses de user story/task do projeto. Mostre uma prévia das mudanças para iniciar (por exemplo, status equivalente a “In progress”) e atribua ao usuário autenticado apenas os itens sem responsável, se isso fizer parte do pedido. Inclua mudanças necessárias de sprint/tags sem apagar valores existentes.
6. Peça confirmação antes de atualizar. Depois do OK, atualize cada item necessário com `userstories_update` / `tasks_update`, sempre com ID e `version` atuais.
7. Use os critérios de aceite como checklist de implementação. Entre em plan mode se a mudança de código não for trivial.

## 6. Fluxo `concluir <#ref>`

1. Leia a user story e suas tasks usando as tools de consulta do fluxo `puxar`.
2. Levante apenas o que foi realmente feito: arquivos/componentes alterados, testes executados e resultados. Não declare testes não executados nem invente informações de merge/commit.
3. Determine, pelas taxonomias do projeto, um status adequado para handoff a teste/revisão. Se não houver um status inequívoco ou se o pedido implicar fechar definitivamente o item, confirme a escolha com o usuário; não escolha um status terminal por suposição.
4. Prepare uma prévia que identifique:
   - o status proposto para a user story e cada task em aberto;
   - tags que serão adicionadas, preservando as existentes;
   - pontos, se aplicáveis: consulte as opções com `statuses_list(resource="points", project=<project_id>)` e papéis com `roles_list(project=<project_id>)`; sugira valores compatíveis com esses resultados e com o escopo real, sem IDs fixos;
   - comentário com resumo, critérios atendidos, mudanças, como testar e pendências;
   - Custom Fields: consulte as definições com `custom_attributes_list(entity="userstory"|"task", project=<project_id>)` e os valores atuais com `custom_attributes_values_get(entity="userstory"|"task", id=<id>)` para a user story e cada task em conclusão. Considere o tipo, as opções disponíveis e o valor atual de cada campo. Proponha preenchimento quando o valor puder ser deduzido do trabalho realmente realizado; preserve valores existentes sem motivo comprovado para alterá-los. Não invente dados de Git, linhas de código, horas ou qualquer outro valor. Se um campo aplicável não puder ser preenchido com segurança, pergunte o valor ao usuário antes de preparar a atualização.
5. Peça confirmação explícita para todas as alterações antes de gravar, inclusive status, pontos, tags, comentário e atributos.
6. Depois do OK, atualize com tools e dados atuais:
   - `userstories_update` com o ID, `version` atual e o mapa completo de `points`/lista completa de `tags` sempre que esses campos forem alterados;
   - `tasks_update` para cada task que realmente deve mudar, cada uma com seu ID e `version` atual;
   - `history_comment_create(entity="userstory", id=<id>, comment=<texto>, version=<version_atual>)`;
   - para cada user story ou task com Custom Fields confirmados para alteração, releia os valores imediatamente antes de gravar com `custom_attributes_values_get(entity="userstory"|"task", id=<id>)` e atualize com `custom_attributes_values_update`, usando o `version` atual retornado e `attributes_values` com os IDs dos atributos como chaves string. Preserve os demais valores existentes e aplique apenas as alterações confirmadas.
7. Se houver conflito de versão, releia o item, reaplique apenas as alterações confirmadas e peça nova confirmação se a prévia mudar.

## 7. Regras gerais

- Nenhuma escrita no Taiga sem prévia e confirmação explícita, inclusive comentários, associação de épico e alterações de status.
- Use os nomes exatos das tools MCP `*` e os schemas anunciados pelo servidor. Statuses e atributos são APIs unificadas: use `statuses_*` com `resource` e `custom_attributes_*` com `entity`; histórico/comentários usam `history_*`.
- Updates exigem o `version` atual. Releia imediatamente antes de atualizar; não reutilize versões antigas nem invente valores de status, papel, ponto ou atributo.
- Custom Fields podem existir em user stories e tasks; consulte a entidade correta e respeite tipos, opções e valores já definidos. Não grave valor inferido sem mostrá-lo na prévia e obter confirmação.
- Em criações multi-projeto, use uma única prévia consolidada e uma única confirmação explícita cobrindo todas as US; não reutilize IDs, statuses, tags, sprints, épicos ou campos personalizados de um projeto em outro.
- Preserve campos existentes que não foram pedidos para alteração. Nunca inclua dados pessoais desnecessários, tokens ou segredos em descrições e comentários.
- Não crie comentários cruzados automaticamente entre as US relacionadas de projetos diferentes, a menos que o usuário peça.

### Contratos das tools e erros comuns

- **Listagens:** respostas paginadas vêm como `{"data": [...], "pagination": {...}}`; com `all=true` ou sem metadados de paginação a resposta é um array puro. Em scripts, normalize com `const items = Array.isArray(r) ? r : r.data`.
- **`project`:** nas tools normais (`*_list`, `*_get`, `search`) use o id numérico; nos `resolver_*` use o slug do projeto (string). Nunca presuma o slug: obtenha-o em `projects_list` ou `projects_get_by_slug`.
- **Referências:** prefira `userstories_get_by_ref`, `tasks_get_by_ref`, `issues_get_by_ref` e `epics_get_by_ref` com `project=<id>` e `ref=<ref>` em vez de resolver + get.
- **`resolver_*`:** retornam um objeto (`project` + campo da entidade, ex.: `us`), não o id solto; use o campo correspondente como `id`.
- **Refs por entidade:** refs de task não são refs de user story. Use `resolver_task` ou `tasks_get_by_ref` para tasks; `resolver_userstory` retorna 404 para refs de task.
- **Busca:** `search` recebe `{project: <id>, text: "<termo>"}`; não existe parâmetro `query`.
