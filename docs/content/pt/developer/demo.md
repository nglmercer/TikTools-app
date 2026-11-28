---
title: "Arquitetura e limites da demonstração no navegador"
docId: "developer.demo"
translationKey: "developer.demo"
locale: "pt"
audience: "developer"
featureStatus: "experimental"
contentStatus: "reviewed"
sourceLocale: "en"
sourceRevision: "f90de71b607d3606d779d9b812a1c0431d8356aa328ddd2cbd573098764f13dc"
translationRevision: "8c8996077bece7496470fb7ea2fa47dabc99b19f76d098fe7ee2b41c943fe7bf"
order: 140
---

# Arquitetura e limites da demonstração no navegador {#browser-demo-architecture-and-limits}

## Objetivo e pré-requisitos {#goal-and-prerequisites}

Explore a interface real do aplicativo com dados sintéticos em um navegador. Use Bun 1.4.4 e a instalação travada do repositório. A entrada explícita da demonstração funciona sem Rust, contas nem um host em execução. Seu runtime e as verificações de aceitação em navegador fazem parte deste repositório.

## Compile e inspecione {#build-and-inspect}

```sh
bun scripts/task.ts docs check
bun scripts/task.ts demo dev
bun scripts/task.ts demo build
bun scripts/task.ts site build
bun scripts/task.ts site preview
```

Para uma prévia local sem commit, use `TIKTOOLS_SITE_ALLOW_DIRTY=1 bun scripts/task.ts site build`. Seu manifesto é marcado como dirty e a publicação o rejeita. A montagem final exige que os dois pacotes informem o mesmo SHA Git limpo e a mesma base; compile novamente depois do commit. Execute um servidor de desenvolvimento ou de prévia somente quando quiser trabalhar no navegador local. `docs` é dono do VitePress e `demo` do pacote web do aplicativo; `site build` os monta em um único site estático. O workspace de documentação mantém sua dependência do VitePress separada da cadeia de ferramentas Vite 8 do aplicativo. Os comandos não devem instalar dependências silenciosamente nem invocar Cargo.

## Preserve o limite do aplicativo {#preserve-the-application-boundary}

`src/web/app/mount-workspace.ts` fornece a fábrica compartilhada de aplicativo/Pinia/router; importá-la não monta nada nem escolhe um transporte. A inicialização explícita da demonstração fornece `src/web/demo/runtime/transport.ts` no limite compartilhado `ControlTransport`/cliente de controle. As amostras puras ficam em `demo/fixtures/base-host.ts`, independentes do Playwright. `shared/lib/app-storage.ts` e `demo/storage.ts` oferecem adaptadores de armazenamento isolados para que uma reinicialização não apague preferências nativas nem outra instância da demonstração. Páginas, widgets e funcionalidades devem usar seus stores de entidade e as chamadas existentes de `src/web/shared/api`. Não crie uma segunda aplicação de imitação, não injete APIs nativas falsas na inicialização nativa normal nem deixe uma requisição da demonstração chegar a um host real.

`demo/scenarios.ts` valida 11 IDs de cenário e as rotas, idiomas e tours permitidos. Os exemplos focados também aceitam `embed=connection|feed|automation|points|overlays`. Cada painel incorporado exige sua rota correspondente e não pode iniciar um tour; combinações inválidas falham na validação. A entrada focada omite a navegação do workspace e mantém as páginas, stores e runtime simulado reais. Todo iframe da documentação também define `framed=1`, que oculta a barra grande `DemoToolbar` dentro do quadro. Os controles compactos Reproduzir/Pausar, Próximo evento e Reiniciar ficam no `DemoFrame` pai; as demonstrações independentes mantêm sua barra completa. `runtime/host.ts` registra handlers explícitos de métodos; a descoberta lista esses handlers, os IDs de requisição são devolvidos em `rpc-response` e efeitos não suportados retornam um erro imediatamente. O host prepara registros fictícios e avança um relógio fixo um passo a cada Próximo evento. Reproduzir e Próximo evento primeiro conectam o criador fictício pelo RPC simulado, se necessário, e depois entregam um evento imediato. Reproduzir continua a cada dois segundos; Pausar interrompe a produção. O estado de reprodução e a contagem de eventos aparecem na barra independente ou nos controles compactos do pai nos quadros da documentação. O fluxo para em 300 passos e mantém no máximo 60 eventos do feed e 60 execuções. As filas de respostas e os registros armazenados têm limites separados. Conectar pela página Connections mantém você nela por padrão; o link destacado para o feed é o guia. A opção de ativação fica na página Connections e persiste por instância da demonstração; vem desativada por padrão.

Os controles da documentação se comunicam com o iframe por uma ponte de mensagens limitada que verifica a origem da mensagem, a janela de origem e o ID da instância. Ela aceita apenas comandos predefinidos de reprodução, reinício e recuperação de conexão; não expõe chamadas RPC arbitrárias.

Reiniciar limpa apenas o prefixo `tiktools.demo.<instance>.*` e recarrega o quadro. Recarregar reinicia singletons de módulo, journals, i18n e diagnósticos. Quadros incorporados diferentes recebem IDs de instância distintos. Ao sair da página, o Vue é desmontado, os stores são liberados, o cliente/transporte é desanexado e os dois temporizadores são limpos. A demonstração não instala uma ponte `window.ipc` nem executa HTTP arbitrário, shell, RCON, scripts de visitantes ou instalação nativa de atualizações. Sua CSP rejeita conexões de rede. Os modelos de log e a simulação de filtros usam funções puras compartilhadas; são exemplos do contrato do frontend, não um substituto da execução em Rust.

A entrada compartilhada `startTour(id, {router, capabilities, taskState})` e o `tourRegistry` exportado ficam em `src/web/features/guided-help/index.ts`. Vinte tours versionados usam alvos estáveis de página e catálogos separados para cada idioma suportado. Eles carregam o Driver.js somente sob demanda, restringem os alvos ao workspace, respeitam movimento reduzido, restauram o foco e cancelam esperas limitadas ao navegar. Dispensar um guia nunca conclui uma tarefa nem executa uma ação do aplicativo; os tours informativos só são concluídos ao terminar o último passo, enquanto os tours de ação ainda exigem estado verificado do host. A seleção de tutorial nomeia a tarefa completa, prepara o cenário correspondente e pausa a reprodução antes de iniciar. O controle de fechar do Driver dispensa o guia; a barra informa o resultado. Reiniciar limpa o progresso versionado desta instância.

## Resultado esperado e status {#expected-result-and-status}

A demonstração mostra navegação, edição local, apresentação de eventos e os estados de recuperação suportados por seu modelo de cenários. Ela não valida sessões reais do TikTok, OBS Browser Source, o comportamento do Wry/nativo, um backend de produção nem vários PCs. Rankings continua oculto; Changes de Automations é somente local, Variables revisadas é trabalho real do produto nativo, Changes de Overlays continua sendo um acompanhamento não integrado e as travas de instalação automática do atualizador são experimentais.

## Componentes e Markdown {#components-and-markdown}

`docs/examples/*.vue` fornece o catálogo renderizado e os trechos de código. Botões pequenos são renderizados diretamente no Markdown sem os estilos globais do desktop. Diálogos com estado, exemplos de layout e páginas do aplicativo usam `DemoFrame`, que monta URLs validadas e que respeitam a base. Os exemplos dos artigos carregam seu iframe sob demanda por padrão. Coloque os exemplos focados ao lado das instruções que demonstram:

```vue
<DemoFrame scenario="connection" locale="pt" panel="connection" title="Pratique sua primeira conexão" />
```

A prop `panel` seleciona a consulta `embed` e a rota focadas. Antes da ativação, um exemplo de artigo mostra um iniciador neutro com seu título e o controle de carregamento; ele não imita a interface do aplicativo. Ao clicar, a interface real é carregada. Cada quadro recebe um ID de instância isolado e Reiniciar limpa apenas essa instância. O link para a demonstração completa remove os modos focado e enquadrado e abre o workspace completo com sua barra independente. Mantenha os passos explicativos e os resultados esperados em Markdown para que o artigo continue útil antes de carregar o exemplo.

A página inicial carrega automaticamente o workspace real com `autoload` e `minimal`. Suas cinco abas de fluxo selecionam conexão, atividade ao vivo, automação, overlays ou pontos, com apenas um iframe ativo montado por vez. Trocar de aba substitui esse quadro em vez de manter cinco aplicativos em execução. Não há interface de imitação nem prévia de cenas.

```vue
<DemoFrame scenario="connection" locale="pt" panel="connection" title="Experimente o TikTools" autoload minimal />
```

`autoload` inicia o iframe depois que o componente é montado; `minimal` oculta o título do artigo, os controles de inicialização e o rodapé de tarefa do quadro para uso dentro do palco da página inicial. A interface real e o comportamento do armazenamento isolado são os mesmos nos dois modos.

Todos os iframes da documentação são renderizados com uma largura fixa de viewport de desktop de **1280 pixels CSS**. `DemoFrame` escala esse viewport por fora do iframe usando uma transformação CSS, de modo que as media queries do aplicativo continuam usando a largura de desktop. **Ajuste automático** é o padrão; o leitor também pode escolher **25%, 50%, 75% ou 100%**. Mudar o zoom preserva o estado atual do aplicativo e não recarrega o quadro.

Os autores podem definir um valor numérico inicial de `scale` e substituir a altura do viewport de desktop com `viewportHeight`:

```vue
<DemoFrame scenario="connection" locale="pt" panel="connection" title="Pratique sua primeira conexão" :scale="0.5" :viewport-height="720" />
```

O pai reserva espaço para o viewport escalado e seu estado de carregamento para evitar deslocar o conteúdo ao redor. Use as props do viewport para configurar o quadro escalado. A opção pública `VITE_TIKTOOLS_PUBLIC_UI_KIT=1` expõe o catálogo de componentes sem ativar todas as ferramentas de desenvolvimento do desktop.

## Recuperação e verificação {#recovery-and-verification}

Reinicie um cenário depois de uma lacuna ou falha deliberadamente simulada. Se ele contatar um serviço externo, pare e repare o limite de transporte. Verifique conteúdo, pacote da demonstração e montagem do site separadamente; uma build da documentação não prova correção nativa. [Testes](testing.md) distingue evidência de host falso, navegador, Rust e aceitação manual.
