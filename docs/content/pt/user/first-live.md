---
title: "Primeira conexão com uma LIVE"
docId: "user.start.first-live"
translationKey: "user.start.first-live"
locale: "pt"
audience: "user"
featureStatus: "available"
contentStatus: "reviewed"
sourceLocale: "en"
sourceRevision: "fff247a8ec59baa1ebf6f4ad0019f456f1f48cfdd95ab624007bda0f7f208c96"
translationRevision: "a3aadc121faf797d0e1b38741c2d95efdcc3336166d0b61ad04ef05f2214a1c1"
order: 30
---

# Primeira conexão com uma LIVE {#first-live-connection}

## Objetivo e pré-requisitos {#goal-and-prerequisites}

Conecte um criador, receba um evento e inspecione seus detalhes antes de ativar automações. Para uma LIVE real, você precisa de uma instalação de desktop funcional, acesso à internet e um criador que esteja transmitindo no momento.

<DocCallout title="Pratique antes da sua transmissão" tone="tip">

Os exemplos abaixo usam os controles reais com dados fictícios. Você pode conectar `demo_creator` sem uma conta do TikTok. Uma demonstração bem-sucedida não valida uma sessão real do TikTok. O login no Cloud é uma conexão separada e não autentica o TikTok.

</DocCallout>

## Conecte-se {#connect}

<DocSteps>

1. **Escolha o criador.** Abra **Conexões** ou use **Conectar** na barra de status inferior. Digite o identificador do criador; o `@` inicial é opcional. Use o identificador, não o nome de exibição.
2. **Escolha as opções de conexão.** Deixe **Usar um cookie de sessão** desativado quando o acesso de visitante for possível. Se a sala exigir sua sessão autorizada, ative o controle e informe o cookie apenas no campo mascarado. Deixe **Monitorar e conectar automaticamente** desativado nesta primeira conexão direta.
3. **Faça a conexão.** Pressione **Conectar** e aguarde o status se estabilizar. Experimente o painel abaixo com `demo_creator` e observe o indicador de conexão.

</DocSteps>

<DemoFrame scenario="connection" locale="pt" panel="connection" title="Pratique sua primeira conexão" />

## Resultado esperado {#expected-result}

O status muda para conectado. Abra **Atividade ao vivo** e aguarde um evento ou peça uma mensagem de chat inofensiva. Confira o criador e o horário e selecione o evento para inspecionar seus detalhes. Selecione o nome ou o avatar de um espectador para inspecionar seu perfil acompanhado.

<DemoFrame scenario="feed" locale="pt" panel="feed" title="Inspecione eventos no feed de exemplo" />

Uma sala ociosa pode legitimamente não produzir novos eventos. Os pontos dependem das regras de pontuação ativas, e os resultados das automações dependem das ações e dos eventos configurados. Receber um evento é a primeira verificação; isso não ativa esses recursos automaticamente.

## Monitoramento e reconexão {#monitoring-and-reconnecting}

Após uma conexão direta bem-sucedida, **Monitorar e conectar automaticamente** pode aguardar o criador entrar ao vivo. Seu status distingue espera, verificação e atividade de conexão. Pare o monitoramento para editar um campo de criador bloqueado. Reconectar ao mesmo criador mantém o feed atual; trocar de criador inicia outro contexto de feed.

## Recuperação {#recovery}

Para um criador offline, confirme que a sala está ao vivo antes de tentar novamente. Para erros de autenticação ou limite de requisições, inspecione **Diagnósticos** e siga a condição informada para nova tentativa; cliques repetidos não corrigem uma sessão expirada no serviço.

<DocCallout title="Mantenha os cookies de sessão privados" tone="warning">

Se um cookie for necessário, obtenha uma sessão autorizada nova e mantenha seu valor fora de capturas de tela, registros e solicitações de suporte. Ele permanece na memória e não é uma credencial reutilizável do Cloud. Desconecte antes de testar outro criador.

</DocCallout>
