---
title: "Adapte receitas práticas de automação"
docId: "user.automations.recipes"
translationKey: "user.automations.recipes"
locale: "pt"
audience: "user"
featureStatus: "available"
contentStatus: "reviewed"
sourceLocale: "en"
sourceRevision: "a927e64c5b7edb066bcc7051b4b6d3912b6e5f8fb842c94982cb101ab30adcba"
translationRevision: "75944c7fc463e45ab8b8d7f3df6b5bf04e6652dfb489521ba093c85565e3576f"
order: 30
---

# Adapte receitas práticas de automação {#adapt-practical-automation-recipes}

## Objetivo e pré-requisitos {#goal-and-prerequisites}

Transforme uma [regra de registro](first-rule.md) funcional em reações com correspondência restrita. Você precisa de um perfil ativo e de campos de evento observados. Comece com ações `core.log`; substitua-as por outro efeito somente após confirmar a correspondência e a frequência.

## Reconhecer um comando de chat {#match-a-chat-command}

O host analisa comandos no estilo bot para você. Quando um comentário começa com um de `!` `/` `-` `.` `$` `>` `?` imediatamente seguido de uma palavra, o evento `live.chat` carrega três campos extras: `event.data.command` (a palavra sem o prefixo, em minúsculas), `event.data.args` (tudo depois da palavra, sem espaços extras) e `event.data.prefix` (o caractere que o espectador usou). O chat comum não carrega nenhum deles, e o host os deriva do próprio comentário, então uma regra nunca remove prefixos nem compara maiúsculas manualmente. O seletor lista a família genérica `live.*`: essas regras já recebem cada evento do TikTok de seu tipo, enquanto os acionadores `tiktok.*` específicos da plataforma e as regras salvas com eles continuam funcionando inalterados.

Crie um evento `live.chat` com `event.data.command` igual (`eq`) a `hello` — sem prefixo, em minúsculas. Registre:

```text
Olá {{ event.user.uniqueId }}
```

Os espectadores podem digitar `!hello`, `/hello` ou `-hello` com qualquer capitalização; a regra corresponde a todos porque a palavra do comando é o verdadeiro critério. Use um tempo de espera por usuário de `30` segundos: limita a repetição de um espectador e permite que outro tenha sua oportunidade independente.

Para um comando com argumentos, adicione uma segunda condição `event.data.args` diferente (`neq`) de um valor vazio, assim o comando sozinho sem argumentos não dispara. Leia os argumentos nos modelos de ação como <code v-pre>{{ event.data.args }}</code> — uma regra de pedido de música os passa diretamente para sua ação de busca, sem configuração de remoção de prefixo. Regras antigas que filtram `event.data.comment` com starts-with continuam funcionando inalteradas.

## Escolher um operador de comparação {#choose-a-comparison-operator}

Cada operador compara o valor do evento em seu caminho com um valor ou uma lista de valores.

| Operador | Comparação | Letras |
| --- | --- | --- |
| `eq` | Igualdade exata; numérica quando ambos os lados são números | Distingue maiúsculas |
| `neq` | Igualdade invertida; com lista significa «não é nenhum de» | Distingue maiúsculas |
| `in` | O valor inteiro iguala uma entrada da lista, espaços ao redor ignorados | Não distingue maiúsculas |
| `contains` | Subcadeia em qualquer parte do valor | Não distingue maiúsculas |
| `starts-with` | Prefixo do valor | Não distingue maiúsculas |
| `not-starts-with` | Prefixo ausente; com lista, todos os prefixos devem estar ausentes | Não distingue maiúsculas |
| `gt` `gte` `lt` `lte` | Comparação numérica; nunca corresponde a texto simples | — |
| `is-true` `is-false` | Estado booleano, sem valor comparado | — |

O truque do texto vazio da receita de comando depende desta tabela: `neq` contra um valor vazio só passa quando o campo contém texto real, porque um campo ausente ou vazio compara igual a ele.

## Registre um presente que atenda aos critérios {#record-a-qualifying-gift}

Crie um evento `tiktok.gift` com `event.data.diamondCount` maior ou igual (`gte`) a `10`. Registre:

```text
Presente {{ event.data.giftName }} de {{ event.user.uniqueId }}
```

Inspecione primeiro os detalhes reais do presente. O valor em diamantes, a contagem de repetições e o indicador de conclusão são campos diferentes. Se quiser uma reação apenas na conclusão, verifique se os dados recebidos fornecem `event.data.repeatEnd` e use a condição booleana verdadeira. Não deduza uma execução por combo concluído apenas de um filtro de nome.

## Limite uma reação compartilhada {#bound-a-shared-reaction}

Crie um evento `tiktok.follow` com intervalo de espera global de `10` segundos. Vincule uma ação curta de registro. Se dois espectadores seguirem durante esse intervalo, a espera global pode suprimir a reação posterior. Use o escopo por usuário quando cada espectador precisar de uma permissão separada.

Para várias ações, ordene a lista e mantenha o modo de todas as ações quando cada etapa for necessária. O modo aleatório escolhe uma ação; não executa todas as etapas em ordem aleatória. Adicione `core.delay` apenas quando as etapas seguintes precisarem aguardar.

## Resultado esperado e status {#expected-result-and-status}

Esses acionadores, filtros de campo e controles de espera estão disponíveis no mecanismo local. Uma execução deve corresponder a um evento aceito que atenda aos critérios, respeitando a espera e o estado de ativação. A aceitação específica do provedor ainda exige uma verificação na sua LIVE real.

## Recuperação {#recovery}

Se uma receita falhar, volte a uma única ação de registro, inspecione os dados e simplifique temporariamente as condições. Não desative os limites de uma transmissão movimentada durante a investigação. Testes de áudio, pontos, HTTP e plugins podem produzir efeitos reais. Confira a [configuração de áudio](../plugins/audio.md), as [variáveis](variables.md) e os [diagnósticos de execução](../preferences/troubleshooting.md) antes de adicionar essas dependências.

Experimente interativamente antes de tocar na sua configuração real:

<DemoFrame scenario="automation" locale="pt" panel="automation" title="Experimente o espaço de automações" />

<TourFrame id="automationEventChat" locale="pt" title="Guia interativo: Eventos de chat e comandos" />

<TourFrame id="automationEventGift" locale="pt" title="Guia interativo: Eventos de presente" />

<TourFrame id="automationEventSocial" locale="pt" title="Guia interativo: Eventos sociais" />

<TourFrame id="automationEventRoom" locale="pt" title="Guia interativo: Eventos de sala" />

<TourFrame id="automationActionHttp" locale="pt" title="Guia interativo: Ações webhook (HTTP)" />

<TourFrame id="automationActionVars" locale="pt" title="Guia interativo: Variáveis em ações" />
