---
title: "Diagnostique uma operação com falha"
docId: "user.preferences.troubleshooting"
translationKey: "user.preferences.troubleshooting"
locale: "pt"
audience: "user"
featureStatus: "available"
contentStatus: "reviewed"
sourceLocale: "en"
sourceRevision: "3035dcf0892f1fba747ab104ed683152b03d356b67d7718e656d0110c9369aa7"
translationRevision: "cea4efc61f76ab9d86e591979a2b28b0da19c3c30b0837231bbec5e2f21782fd"
order: 30
---

# Diagnostique uma operação com falha {#diagnose-a-failed-operation}

## Objetivo e pré-requisitos {#goal-and-prerequisites}

Identifique o componente com falha e colete um relatório útil sem disparar efeitos repetidamente. Você precisa da versão do aplicativo, do horário aproximado da falha e da operação tentada. Mantenha um [backup](backups.md) antes de redefinir ou substituir dados.

## Inspecione a evidência mais próxima {#inspect-the-nearest-evidence}

1. Leia o erro na área onde a falha ocorreu. Selecione **Ver logs** em seu status (exibido em erros de conexão LIVE, de servidor de plugin, de conta e de atualização) para abrir **Diagnostics** com as entradas relacionadas. O aplicativo desktop não tem um item Diagnostics na barra lateral: o painel só abre a partir dessas ações e, em uma janela estreita (menos de 768 px), abre como uma página inteira que leva você de volta ao ponto de origem. A demo interativa lista Diagnostics na barra lateral.
2. Filtre por origem, nível ou texto. Origens úteis incluem LIVE, monitoramento, plugins, conta, sincronização, atualizações, transporte, catálogo, instalação e colaboração.
3. Selecione a entrada relevante e guarde horário, código, identificadores de solicitação/entidade e descrição curta. Expanda os detalhes quando disponíveis.
4. Copie os diagnósticos filtrados ou exporte o relatório de texto. Se a cópia/exportação falhar, use o texto alternativo exibido. Revise antes de compartilhar; remova tokens privados, cookies, links de convite e conteúdo pessoal.
5. Inclua uma reprodução curta: página, criador/perfil/plugin selecionado, ação realizada, resultado esperado e resultado real. Explique se aconteceu antes ou depois de uma atualização.

## Isole falhas comuns {#isolate-common-failures}

Para um feed vazio, limpe pesquisa e filtros, retome a rolagem e confirme a [conexão](../live/connections.md). Rolagem pausada não é desconexão. Um indicador de perda de exibição não comprova que pontos ou análises perderam o mesmo evento.

Para uma automação sem execução, verifique perfil ativo, ativação de evento/ação, acionador, caminhos de campos dos filtros e intervalo de espera. Inspecione o histórico antes de alterar efeitos. **Test** pode executar ações de áudio, HTTP, pontos e plugins.

Para uma falha de plugin, leia o erro da tarefa de instalação ou conexão. Para o Cloud, confira o estado da conta e a área afetada em vez de substituir um cookie do TikTok. Para overlays, inspecione o status do gateway e a configuração da fonte. Para atualizações, use as [instruções de atualização manual](../updates.md) quando a instalação estiver indisponível.

## Resultado esperado e status {#expected-result-and-status}

Filtragem, cópia e exportação de texto de diagnósticos estão disponíveis. Um aplicativo empacotado também precisa dos recursos web e do ambiente de execução da plataforma. No Linux, confira o ambiente GTK/WebKitGTK compatível e a sessão X11/XWayland; no Windows, confira o WebView2. Consulte [requisitos](../requirements.md) para o escopo de instalação.

## Recuperação {#recovery}

Tente novamente após corrigir a causa específica. Para conflitos de revisão, recarregue e revise o estado salvo atual. Para um comando remoto não confirmado, inspecione seu diário/status antes de enviar outro: um tempo limite pode ocorrer após um efeito bem-sucedido. Se a inicialização falhar, informe pacote/versão e registro de inicialização em vez de excluir o diretório de dados.

<TourFrame id="diagnostics" locale="pt" title="Demonstração: diagnósticos" />

## Detalhes de operação {#operational-details}

Diagnostics é um registro da interface em memória, limitado a 2.000 entradas ou 2 MiB. Agrupa repetições em cinco segundos. Mostra inicialmente 100; exportar inclui todas as entradas filtradas, enquanto **Limpar** apaga o registro inteiro. Copie/exporte antes de fechar, reiniciar, limpar ou trocar/sair de uma conta Cloud conhecida: essas mudanças esvaziam o histórico.

Sem janela, procure o `tiktools.log` nativo em `%LOCALAPPDATA%/TikTools/logs` no Windows ou `${XDG_DATA_HOME:-~/.local/share}/TikTools/logs` no Linux. `TIKTOOLS_HOME` altera a raiz e `TIKTOOLS_LOG_DIR` substitui o diretório dos logs. Se o próprio registro falhar, o arquivo pode não existir; preserve o erro de terminal/inicialização disponível. Logs nativos não garantem a redação da interface: revise tudo antes de compartilhar.

## Operações de linha de comando {#command-line-operations}

Cada operação deste guia também está disponível na CLI — offline, scriptável e apta para agentes. As linhas de uso são sintaxe do parser e permanecem em inglês em todos os idiomas.

<!--@include: ../../../../.generated/cli-domain-system.pt.md-->

Consulte a [referência completa de comandos](../../developer/cli.md) para as convenções, a saída JSON e os marcadores de operações destrutivas.
