---
title: "Configure regras de pontos"
docId: "user.points.rules"
translationKey: "user.points.rules"
locale: "pt"
audience: "user"
featureStatus: "available"
contentStatus: "reviewed"
sourceLocale: "en"
sourceRevision: "7a5005919428a41f471ef978adcefa865ab0ffb09f8d80cff8fee2b0464773ef"
translationRevision: "298cba34bd786f07d603e0b0bf6c3598e2cde0f7cb31c015c291e831825aa282"
order: 10
---

# Configure regras de pontos {#configure-point-rules}

## Objetivo e pré-requisitos {#goal-and-prerequisites}

Escolha como a atividade recebida ganha sua moeda local e depois verifique uma atribuição simples. Você precisa do TikTools em execução e de um criador conhecido para uma verificação posterior em LIVE. Regras de pontos e ações de automação são separadas: uma regra pode atribuir pontos mesmo sem nenhuma automação criada.

<DocCallout title="Teste uma fonte por vez" tone="tip">

Comece apenas com o chat, a um ponto por mensagem. Assim fica fácil conferir o saldo esperado antes de adicionar presentes, curtidas ou bônus de assinante. São pontos locais do aplicativo, não moeda do TikTok nem promessa de pagamento.

</DocCallout>

## Defina a política de ganhos {#set-the-earning-policy}

<DocSteps>

1. **Dê um nome à moeda.** Abra **Pontos**, localize **Regras de pontos** e escolha um **Nome da moeda** reconhecível, como `Estrelas`.
2. **Escolha as fontes.** Cada fonte tem sua própria taxa e interruptor de ativação: Moedas de presentes, Mensagens do chat, Curtidas, Compartilhamentos, Seguidores e Entradas. Para a primeira verificação, ative apenas **Mensagens do chat** com `1` ponto. Deixe o **Bônus de assinante** em `0`.
3. **Defina a progressão de níveis.** Configure **Pontos por nível**, por exemplo `100`. O editor impõe um mínimo de `10`; as taxas não podem ser negativas.
4. **Salve a política.** Selecione **Salvar regras** e aguarde a confirmação. **Descartar** restaura a configuração salva enquanto você ainda está editando.

</DocSteps>

<DemoFrame scenario="points" locale="pt" panel="points" title="Explore as regras e os saldos de pontos" />

Conecte-se por [Conexões](../live/connections.md), observe um novo evento de chat no [feed](../live/feed.md), use **Atualizar classificação** e pesquise esse espectador.

As taxas de presentes e curtidas usam as quantidades de contribuição recebidas. Por exemplo, uma contribuição de `10` curtidas a `0.1` ponto por curtida produz `1` ponto antes de qualquer bônus aplicável. Uma linha exibida no feed não é necessariamente uma unidade de contribuição. Alterar as taxas define a política para atribuições seguintes; não recalcula o passado.

## Resultado esperado e status {#expected-result-and-status}

Regras locais, saldos de espectadores e controles manuais de adicionar/deduzir estão disponíveis. Com a configuração isolada de chat, uma nova mensagem aceita deve aumentar em um o saldo do espectador. Os níveis seguem o valor configurado de pontos por nível.

<DocCallout title="Compare o saldo resultante" tone="info">

Uma automação que também atribui pontos pode adicionar uma segunda atribuição. Se um espectador receber mais do que o ponto isolado do chat, verifique as fontes habilitadas e as automações ativas.

</DocCallout>

## Recuperação {#recovery}

Verifique primeiro o interruptor da fonte, a taxa salva e o identificador do espectador. Os controles de redefinição ficam bloqueados durante conexões LIVE ativas/em andamento. Desconecte antes de uma redefinição planejada, leia sua confirmação e mantenha um [backup com o aplicativo fechado](../preferences/backups.md) antes de limpar saldos acumulados.

## Detalhes de operação {#operational-details}

<DocCallout title="Entenda o alcance da redefinição" tone="warning">

O menu da linha redefine um espectador para 0 pontos e nível 1 e acrescenta um marcador de redefinição. **Zerar todos os pontos** afeta todos os espectadores armazenados nesta instalação, entre criadores: define todos os saldos como 0 e os níveis como 1 e apaga o histórico de transações de pontos. Mantém os registros de espectadores e os contadores acumulados, e não limpa o feed nem o Analytics. Desconecte a LIVE, exporte um backup com o aplicativo fechado e leia o alcance antes de confirmar.

</DocCallout>

Ajustes manuais positivos usam o bônus de assinante salvo: +100 com bônus de 50% concede +150 a um assinante. Um ajuste de −100 não recebe esse bônus; os saldos param em zero. Confira o saldo resultante em vez de presumir que o delta informado é exato. A tabela busca apenas na sua captura dos 100 primeiros; um nome ausente não comprova que o espectador não tenha registro salvo.

## Operações de linha de comando {#command-line-operations}

Cada operação deste guia também está disponível na CLI — offline, scriptável e apta para agentes. As linhas de uso são sintaxe do parser e permanecem em inglês em todos os idiomas.

<!--@include: ../../../../.generated/cli-domain-points.pt.md-->

Consulte a [referência completa de comandos](../../developer/cli.md) para as convenções, a saída JSON e os marcadores de operações destrutivas.

<TourFrame id="points" locale="pt" title="Guia interativo: Pontos" />
