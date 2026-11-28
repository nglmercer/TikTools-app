---
title: "Crie sua primeira regra de registro"
docId: "user.automations.first-rule"
translationKey: "user.automations.first-rule"
locale: "pt"
audience: "user"
featureStatus: "available"
contentStatus: "reviewed"
sourceLocale: "en"
sourceRevision: "64e2d140d4c3150730dbfd25b908ed58cb44ff8d7471ddc719aa15637c24f83a"
translationRevision: "8cbcaeb5d1683cbf71a3593cc235d16f0c7d5a6b59412e20a93a1b046edb0136"
order: 20
---

# Crie sua primeira regra de registro {#create-your-first-logging-rule}

## Objetivo e pré-requisitos {#goal-and-prerequisites}

Transforme um evento de chat em uma linha de registro local legível. Você precisa de um host de desktop em execução e acesso a **Automações**. Não é necessária conta do Cloud, serviço de áudio nem destino externo.

<DocCallout title="Comece com um resultado visível e local" tone="tip">

Mantenha a primeira regra apenas com registro para poder inspecionar seu resultado. Use texto de chat fictício ou não sensível: o registro armazena a mensagem renderizada. O exemplo interativo usa um workspace de amostra preparado que você pode reiniciar.

</DocCallout>

## Crie a ação {#create-the-action}

<DocSteps>

1. **Abra o editor de ações.** Vá para **Automações → Ações** no perfil que deseja usar.
2. **Dê um nome à ação.** Crie uma ação do tipo **Write to the log** (`core.log`) chamada `Verificação do chat`.
3. **Defina a mensagem.** Informe o modelo abaixo em **Mensagem**, depois salve e ative a ação.

</DocSteps>

```text
Verificação do chat: {{ event.user.uniqueId }} disse {{ event.data.comment }}
```

`event.data.comment` é a mensagem de chat normalizada; `event.user.uniqueId` é o identificador do espectador. O nome de exibição usa um campo diferente.

<DemoFrame scenario="automation" locale="pt" panel="automation" title="Explore ações e eventos de exemplo" />

## Crie o evento {#create-the-event}

<DocSteps>

1. **Escolha o acionador.** Abra **Eventos**, crie `Evento de verificação do chat` e selecione `tiktok.chat`.
2. **Vincule a ação.** Adicione apenas `Verificação do chat` e mantenha o modo normal de todas as ações.
3. **Estabeleça uma referência.** Deixe os filtros vazios para o primeiro teste com amostra. Defina um intervalo de espera global de `10` segundos para limitar o tráfego real depois.
4. **Teste o resultado.** Salve e revise qualquer prévia de alteração. Com apenas a ação de registro vinculada, use **Executar teste** e inspecione a execução retornada e o texto do registro. Uma amostra fornecida pelo host não comprova conectividade real com o TikTok.
5. **Restrinja a regra.** Adicione uma condição sobre `event.data.comment`, operador igual (`eq`), valor `!hello`. Salve novamente e ative explicitamente o evento.
6. **Verifique um chat real.** Conecte-se a uma [LIVE](../live/connections.md) em que tenha autorização para testar. Observe uma nova mensagem `!hello` no [feed](../live/feed.md) e depois confira o histórico da automação quando o intervalo de espera permitir.

</DocSteps>

## Resultado esperado e status {#expected-result-and-status}

A ação de registro local e o acionador de chat estão disponíveis. Uma amostra deve produzir um resultado de registro legível. Um chat real correspondente deve produzir uma execução com o identificador e a mensagem reais do espectador; outros textos de chat devem falhar na condição de correspondência exata.

<DocCallout title="Verifique o caminho completo" tone="info">

Confirme o perfil ativo, a ação ativada, o evento ativado, a mensagem correspondente e o intervalo de espera já decorrido. Ver um chat no feed, por si só, não comprova que uma automação foi executada.

</DocCallout>

## Recuperação {#recovery}

Se uma amostra deixar de corresponder após adicionar o filtro, o comentário fornecido pode ser diferente de `!hello`. Verifique os campos do evento real, o perfil ativo e os estados de ativação em vez de disparar repetidamente. Testes podem executar efeitos; manter esta regra apenas com registro torna seu efeito previsível. Desative o evento ao terminar ou continue com as [receitas](recipes.md).

<TourFrame id="automationEvents" locale="pt" title="Guia interativo: Automações: eventos" />

<TourFrame id="automationActions" locale="pt" title="Guia interativo: Automações: ações" />
