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

## Regras prioritárias

1. **Em modo de planejamento, nunca escreva no Taiga**, mesmo que o usuário peça ou confirme a escrita. São permitidas apenas consultas, análise e prévia. Não crie nem atualize US, tasks, atributos, comentários, vínculos, tags ou qualquer outro dado. Informe que a execução depende de sair do modo de planejamento; depois da troca, atualize os dados e obtenha confirmação explícita da prévia antes de gravar.
2. Fora do modo de planejamento, toda escrita exige prévia e confirmação explícita, inclusive criação de tasks, comentários, associação de épico, campos personalizados e alterações de responsável ou status. Uma confirmação não autoriza mudanças diferentes das apresentadas.
3. Em `criar`, `puxar` e `concluir`, consulte e trate todos os Custom Fields da US e das tasks envolvidas conforme §3.1. Ao concluir, nenhum campo aplicável pode permanecer sem valor verificável.
4. Ao puxar, se o pedido não indicar outro responsável, atribua a US ao usuário autenticado, mesmo que já tenha outro responsável. Ao puxar ou concluir, crie as tasks necessárias que ainda não existam, atribuídas ao responsável resultante da US. Ao concluir, todas as tasks da US devem ficar em um status fechado.

## 1. Resolver o projeto e os dados atuais

### 1.1 Vários projetos no workspace

Quando a pasta de trabalho contiver mais de um projeto local (repositórios distintos, serviços e projetos satélites):

1. Descubra os projetos Taiga candidatos com `projects_list` (use `all=true` quando precisar de todos) e relacione as pastas locais aos projetos Taiga por nome/slug. Identifique também o nome do repositório de cada projeto local (pelo repositório Git/remoto) para uso nas descrições (§3). Se o vínculo não for inequívoco ou não houver correspondência, pergunte ao usuário; não presuma o mapeamento pelo nome da pasta nem presuma slugs/IDs. Informe um projeto local sem projeto Taiga correspondente em vez de descartá-lo silenciosamente.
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

Ao redigir descrições de user stories e tasks, identifique a aplicação pelo **nome do repositório** e não pelo caminho ou nome da pasta local. Sempre que a descrição referenciar a aplicação ou um componente alterado, referencie o repositório da aplicação correspondente. Obtenha o nome do repositório pelo repositório Git/remoto ou por evidência inequívoca do workspace; se não for possível determiná-lo com segurança, pergunte ao usuário antes de montar a prévia. O mapeamento entre pastas locais e projetos Taiga (§1.1) serve apenas para resolver o projeto e não deve ser reproduzido nas descrições.

### 3.1 Custom Fields e métricas

- Em cada fluxo, liste todas as definições de Custom Fields da US e das tasks do projeto. Para cada item existente envolvido, leia também seus valores com `custom_attributes_values_get`. Para itens ainda não criados, prepare os valores a partir das definições antes da criação.
- Preencha todos os campos aplicáveis que estejam vazios, respeitando tipo e opções, com informações fornecidas pelo usuário ou comprovadas pelo contexto e pelo trabalho. Preserve valores existentes, inclusive `0` e `false`, salvo correção justificada e confirmada. Se não souber se um campo é aplicável, pergunte; não o descarte silenciosamente.
- Na criação ou ao puxar, se um valor ainda não puder ser conhecido, informe-o na prévia como pendente e tente obtê-lo do usuário; não invente dados. A pendência pode ser adiada até a conclusão. Ao concluir, peça todos os valores aplicáveis ainda desconhecidos e interrompa a conclusão até obtê-los; não declare o fluxo concluído com campos pendentes.
- Inclua na prévia os campos e valores a gravar, os existentes preservados e as pendências. Depois da confirmação e fora do modo de planejamento, grave os valores confirmados de cada item, inclusive recém-criado: leia `custom_attributes_values_get` imediatamente antes de `custom_attributes_values_update`, use a versão retornada e mescle os valores existentes com as alterações confirmadas, usando IDs dos atributos como chaves string. Campos personalizados são atualizados separadamente da criação da US ou task.
- Quando houver solicitação ou campo para **total de linhas alteradas**, calcule `linhas adicionadas + linhas removidas`, não a diferença líquida. Determine e informe a fonte e o escopo da comparação por repositório e intervalo; inclua mudanças ainda não commitadas apenas se pertencerem ao escopo, sem contar alterações duas vezes. Para arquivos binários, dados indisponíveis ou escopo ambíguo, informe a limitação e peça orientação em vez de presumir zero ou inventar um total. Mostre os valores individuais e a soma na prévia.

### 3.2 Tasks e responsável

- Em `puxar` e `concluir`, liste todas as tasks da US, inclusive fechadas, seguindo a paginação. Compare-as com o plano, os critérios de aceite e, na conclusão, o trabalho comprovadamente realizado; proponha as tasks necessárias ainda não representadas. Não crie duplicatas: se a equivalência for incerta, pergunte. Não invente trabalho nem crie task artificial apenas para cumprir uma contagem.
- As novas tasks ficam vinculadas à US e atribuídas ao `assigned_to` resultante da US. Se não houver responsável ao concluir, peça ao usuário que o indique antes de criar tasks; não presuma outro responsável. Preserve os responsáveis das tasks existentes, salvo pedido explícito de alteração.
- Inclua na prévia cada task a criar, seu responsável, status e Custom Fields; indique também as tasks existentes que serão alteradas. Siga a confirmação e as regras de preenchimento e versão das demais operações.

## 4. Fluxo `criar`

1. Leia o plano do argumento, arquivo indicado ou conversa atual.
2. Identifique os projetos relacionados à demanda (§1.1), o usuário autenticado e, para cada projeto, se aplicável, a sprint e um épico aberto relacionado (`epics_list(project=<project_id>)`). Só associe um épico após o usuário confirmar.
3. Para cada projeto relacionado, consulte os statuses e prepare uma user story própria em estado inicial adequado, com descrição adaptada ao escopo daquele projeto — referenciando o repositório da aplicação conforme §3 — e tasks específicas dele. Não presuma que um status chamado `New` ou um ID específico exista.
4. Consulte e prepare os Custom Fields da US e das tasks (§3.1). Mostre a prévia consolidada, agrupada por projeto, incluindo o mapeamento pasta local → projeto Taiga e a relação entre as US que serão criadas. Para cada projeto, exiba projeto, título, descrição, sprint, tags, épico candidato, responsável, status, tasks, campos e pendências.
5. Fora do modo de planejamento, peça uma única confirmação explícita consolidada antes de gravar qualquer dado. Se o usuário confirmar apenas parte dos projetos, crie somente essa parte e não grave os demais.
6. Depois do OK e fora do modo de planejamento, crie as user stories e todas as tasks mostradas na prévia, projeto por projeto; não encerre o fluxo após criar apenas as user stories. Para cada projeto:
   - crie a user story com `userstories_create` (project, subject e os campos escolhidos, como description, status, milestone, assigned_to e tags);
   - associe o épico confirmado com `epics_related_userstories_add`;
   - crie cada task da prévia com `tasks_create` (project, subject, user_story=<id da user story criada> e os campos escolhidos, como milestone, status e assigned_to);
   - preencha os Custom Fields confirmados da US e de cada task criada conforme §3.1;
   - se a criação da user story de um projeto falhar, não tente criar as tasks desse projeto e continue os demais projetos. Informe quais itens foram criados e quais falharam; não repita criações bem-sucedidas.
7. Informe refs e links devolvidos, agrupados por projeto, e qualquer falha parcial. Não repita uma criação bem-sucedida só porque uma etapa posterior falhou.

## 5. Fluxo `puxar <#ref>`

1. Resolva o projeto antes de usar a referência; em workspace com vários projetos, refs podem colidir entre projetos, então exija projeto explícito ou pergunte qual projeto usar antes de ler ou alterar. Converta `#ref` para o número esperado pela tool.
2. Leia a user story com `userstories_get_by_ref(project=<project_id>, ref=<ref>)` e todas as tasks com `tasks_list(project=<project_id>, user_story=<user_story_id>)`.
3. Se precisar dos comentários/histórico, use `history_get(entity="userstory", id=<user_story_id>)`.
4. Resuma objetivo, expectativa, critérios de aceite, tasks e seus statuses, épico e responsável.
5. Consulte os statuses de US e task. Resolva o responsável indicado no pedido ou, na ausência dele, use `users_me` e proponha atribuir a US ao usuário autenticado, mesmo se já houver outro responsável. Verifique a participação no projeto quando necessário; se a atribuição não for possível, informe o bloqueio e pergunte. Preserve responsáveis das tasks existentes, salvo pedido explícito.
6. Identifique as tasks faltantes conforme §3.2 e consulte os Custom Fields conforme §3.1. Mostre a prévia de responsável, status para iniciar, tasks a criar/alterar, campos e pendências. Inclua mudanças necessárias de sprint/tags sem apagar valores existentes.
7. Use os critérios de aceite como checklist de implementação. Se a mudança de código não for trivial, planeje antes de qualquer escrita no Taiga; enquanto estiver em modo de planejamento, siga as regras prioritárias e não grave nada.
8. Fora do modo de planejamento e após confirmação da prévia, atualize a US e as tasks existentes necessárias com `userstories_update` / `tasks_update`, crie as tasks faltantes confirmadas com `tasks_create` e preencha os Custom Fields confirmados conforme §3.1. Use IDs e versões atuais. Informe itens criados, atualizados, pendências e falhas parciais; não repita criações bem-sucedidas.

## 6. Fluxo `concluir <#ref>`

1. Leia a US e todas as suas tasks usando as tools de consulta do fluxo `puxar`. Levante apenas o que foi realmente feito: arquivos/componentes alterados, testes executados e resultados. Não declare testes não executados nem invente informações de merge/commit.
2. Identifique tasks faltantes e seu responsável conforme §3.2. Consulte os statuses de task do projeto e selecione um status com `is_closed=true`: prefira o status fechado inequivocamente correspondente a “Closed”; se não houver opção inequívoca, pergunte. Todas as tasks existentes ainda abertas e as novas deverão ficar fechadas, inclusive as atribuídas a outras pessoas; preserve os respectivos responsáveis. Mantenha tasks já fechadas em seu status, salvo pedido diferente.
3. Determine separadamente o status da US pelas taxonomias do projeto: para handoff, proponha o status adequado a teste/revisão. Se não houver escolha inequívoca ou o pedido implicar fechar definitivamente a US, confirme a escolha com o usuário; fechar as tasks não implica fechar a US automaticamente.
4. Consulte e prepare todos os Custom Fields da US e das tasks existentes e novas conforme §3.1. Solicite os valores aplicáveis não comprovados antes de concluir. Se houver impedimento para fechar uma task ou preencher campos, informe-o e não declare a conclusão como bem-sucedida.
5. Prepare uma prévia que identifique:
   - status proposto para a US e status fechado de cada task aberta ou a criar; tasks já fechadas que permanecerão como estão;
   - tasks faltantes, vínculo com a US e responsável de cada uma; tags adicionadas, preservando as existentes;
   - pontos, se aplicáveis: consulte `statuses_list(resource="points", project=<project_id>)` e `roles_list(project=<project_id>)`; sugira valores compatíveis com os resultados e o escopo real, sem IDs fixos;
   - comentário com resumo, critérios atendidos, mudanças, como testar e pendências;
   - Custom Fields, valores preservados e valores propostos para cada item, além da fonte e cálculo de linhas alteradas quando aplicável.
6. Fora do modo de planejamento, peça confirmação explícita para todas as alterações antes de gravar. Depois do OK:
   - crie as tasks faltantes confirmadas com `tasks_create`, vinculadas à US e atribuídas ao seu responsável;
   - preencha os Custom Fields confirmados da US e de cada task existente ou criada conforme §3.1;
   - feche todas as tasks que ainda não estejam fechadas com `tasks_update`, usando ID e `version` atuais. Reconsulte as tasks para verificar que todas ficaram fechadas;
   - somente após verificar os campos aplicáveis e o fechamento das tasks, atualize a US com `userstories_update`, usando ID e `version` atual e o mapa completo de `points`/lista completa de `tags` quando alterados;
   - releia a versão atual da US após a atualização e registre o comentário confirmado com `history_comment_create(entity="userstory", id=<id>, comment=<texto>, version=<version_atual>)`.
7. Se qualquer etapa falhar, informe os itens concluídos e os pendentes, sem declarar sucesso integral nem repetir criações bem-sucedidas. Em conflito de versão, releia o item, reaplique apenas alterações confirmadas e peça nova confirmação se a prévia mudar. Se surgirem novas tasks ou campos não previstos, refaça a prévia antes de alterá-los.

## 7. Regras gerais

- Nenhuma escrita no Taiga em modo de planejamento; fora dele, nenhuma escrita sem prévia e confirmação explícita.
- Use os nomes exatos das tools MCP e os schemas anunciados pelo servidor. Statuses e atributos são APIs unificadas: use `statuses_*` com `resource` e `custom_attributes_*` com `entity`; histórico/comentários usam `history_*`.
- Updates exigem o `version` atual. Releia imediatamente antes de atualizar; não reutilize versões antigas nem invente valores de status, papel, ponto ou atributo.
- Custom Fields podem existir em user stories e tasks; consulte a entidade correta e respeite tipos, opções e valores já definidos. Não grave valor inferido sem mostrá-lo na prévia e obter confirmação.
- Em criações multi-projeto, use uma única prévia consolidada e uma única confirmação explícita cobrindo todas as US; não reutilize IDs, statuses, tags, sprints, épicos ou campos personalizados de um projeto em outro.
- Preserve campos existentes que não precisem mudar pelas regras desta skill nem tenham sido pedidos para alteração. Nunca inclua dados pessoais desnecessários, tokens ou segredos em descrições e comentários.
- Não crie comentários cruzados automaticamente entre as US relacionadas de projetos diferentes, a menos que o usuário peça.

### Contratos das tools e erros comuns

- **Listagens:** respostas paginadas vêm como `{"data": [...], "pagination": {...}}`; com `all=true` ou sem metadados de paginação a resposta é um array puro. Em scripts, normalize com `const items = Array.isArray(r) ? r : r.data`.
- **`project`:** nas tools normais (`*_list`, `*_get`, `search`) use o id numérico; nos `resolver_*` use o slug do projeto (string). Nunca presuma o slug: obtenha-o em `projects_list` ou `projects_get_by_slug`.
- **Referências:** prefira `userstories_get_by_ref`, `tasks_get_by_ref`, `issues_get_by_ref` e `epics_get_by_ref` com `project=<id>` e `ref=<ref>` em vez de resolver + get.
- **`resolver_*`:** retornam um objeto (`project` + campo da entidade, ex.: `us`), não o id solto; use o campo correspondente como `id`.
- **Refs por entidade:** refs de task não são refs de user story. Use `resolver_task` ou `tasks_get_by_ref` para tasks; `resolver_userstory` retorna 404 para refs de task.
- **Busca:** consulte o schema atual de `search` antes de usá-la; não presuma parâmetros.

### Cenários de verificação

Antes de executar ou revisar o fluxo, confira estes comportamentos:

- **Planejamento:** mesmo com um pedido explícito e uma confirmação, nenhuma tool de escrita é chamada; ao sair do modo, os dados são relidos e a prévia é confirmada.
- **Atribuição:** ao puxar uma US atribuída a outra pessoa, sem responsável indicado no pedido, a prévia propõe o usuário autenticado; novas tasks ficam atribuídas a ele. Tasks existentes mantêm seus responsáveis.
- **Tasks existentes:** tasks equivalentes, inclusive fechadas, não são recriadas. Tasks realmente faltantes são incluídas na prévia de `puxar` ou `concluir`.
- **Conclusão:** todas as tasks abertas, inclusive de outras pessoas e as recém-criadas, ficam em status fechado; uma falha ou novo item inesperado impede declarar sucesso integral. O status da US é decidido separadamente.
- **Campos:** definições e valores de US e tasks são consultados em cada fluxo; `0` e `false` são preservados. Valor desconhecido pode ficar pendente em `criar` ou `puxar`, mas bloqueia `concluir` até ser informado.
- **Repositório nas descrições:** descrições de US e tasks referenciam o nome do repositório da aplicação, não o caminho ou nome da pasta local (por exemplo, `backend`); se o repositório não for inequívoco, a prévia pergunta antes de usar um nome.
- **Linhas:** para 120 adicionadas e 35 removidas, o total é 155; escopo incerto ou contagem indisponível não resulta em número inventado.
- **Falha parcial:** depois de uma criação bem-sucedida, falhas posteriores não provocam recriação do mesmo item; informe claramente o que falta fazer.
