---
title: "Gerencie conexões com LIVE"
docId: "user.live.connections"
translationKey: "user.live.connections"
locale: "pt"
audience: "user"
featureStatus: "available"
contentStatus: "reviewed"
sourceLocale: "en"
sourceRevision: "6bd6b2393d91b43b3b626c73dd976fcc9e255e07be11050c798bec7d71cfcdfe"
translationRevision: "9cdca64276214d942a2e5b387a2dd9710dae8da0f3c1333d9faf7cac4bf75c9e"
order: 10
---

# Gerencie conexões com LIVE {#manage-live-connections}

## Objetivo e pré-requisitos {#goal-and-prerequisites}

Conecte-se a um criador específico, entenda a reconexão e configure servidores de plugins de forma independente. Você precisa de uma [instalação de desktop](../installation.md) funcional, acesso à rede e o identificador do criador. Confira os [requisitos](../requirements.md) antes de diagnosticar problemas do sistema operacional.

## Conecte-se de forma consciente {#connect-deliberately}

1. Abra **Connections**. Digite o identificador, com ou sem `@`; um nome de exibição não é o mesmo identificador.
2. Comece com **Usar um cookie de sessão** desligado. Se o TikTok exigir uma sessão autorizada, ative-o e digite o cookie apenas no campo mascarado. Cookies permanecem na memória; não os cole em diagnósticos nem configurações do Cloud.
3. Deixe **Monitor and auto-connect** desligado para uma tentativa direta e selecione **Connect**. Leia o status e qualquer erro antes de tentar novamente.
4. Confira no [Live feed](feed.md) o criador correto e um evento novo. Uma sala conectada, mas silenciosa, pode não mostrar atividade.
5. Use **Reconnect** para o mesmo criador ou **Disconnect** antes de trocar de criador. Durante uma tentativa em andamento, **Cancel** interrompe essa tentativa.

Após uma conexão direta bem-sucedida, ative o monitoramento para aguardar um criador entrar ao vivo. Esperar e verificar são diferentes de estar conectado. Pare o monitoramento antes de editar um identificador bloqueado. Selecionar um criador recente inicia uma conexão; faz mais do que preencher o campo.

O explorador oferece salas descobertas, mas os resultados podem ficar desatualizados. Atualize antes de presumir que uma sala ainda está disponível. As conexões de servidores de plugins no painel inferior configuram seus próprios serviços; um plugin conectado não estabelece autenticação no TikTok ou no Cloud.

## Resultado esperado e status {#expected-result-and-status}

Conexões diretas, monitoramento e controles de conexão de plugins estão disponíveis. Reconectar ao mesmo criador preserva o contexto do feed atual; trocar de criador inicia outro contexto. O acesso real ao TikTok depende da sala e da sessão no serviço e não é garantido por um teste local bem-sucedido.

## Recuperação {#recovery}

Para salas offline, verifique se o criador está ao vivo. Para erros de sessão ou limite de requisições, siga a condição informada para tentar novamente. Cliques repetidos em reconectar não renovam a autenticação. Use a [solução de problemas](../preferences/troubleshooting.md) para coletar o componente com falha e o horário sem expor credenciais.

Experimente interativamente antes de tocar na sua configuração real:

<DemoFrame scenario="connection" locale="pt" panel="connection" title="Experimente o painel de conexão LIVE" />

## Operações de linha de comando {#command-line-operations}

Cada operação deste guia também está disponível na CLI — offline, scriptável e apta para agentes. As linhas de uso são sintaxe do parser e permanecem em inglês em todos os idiomas.

<!--@include: ../../../../.generated/cli-domain-live.pt.md-->

Consulte a [referência completa de comandos](../../developer/cli.md) para as convenções, a saída JSON e os marcadores de operações destrutivas.

<TourFrame id="feed" locale="pt" title="Guia interativo: Feed ao vivo" />

<TourFrame id="feedInspector" locale="pt" title="Guia interativo: Inspetor do feed" />

<TourFrame id="connection" locale="pt" title="Guia interativo: Conectar um criador" />

<TourFrame id="connectionRecovery" locale="pt" title="Guia interativo: Recuperação de conexão" />
