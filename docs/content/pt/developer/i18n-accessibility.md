---
title: "Internacionalização e acessibilidade"
docId: "developer.i18n-accessibility"
translationKey: "developer.i18n-accessibility"
locale: "pt"
audience: "developer"
featureStatus: "available"
contentStatus: "reviewed"
sourceLocale: "en"
sourceRevision: "993add2377a4d0998858bafc0fe34c126cd867191f638c8a69503cc5b6ac02ad"
translationRevision: "b1498d2b12b37c3eadb1101b2fdeff197195a0d211a4e3a7dd28e8fab53d752d"
order: 120
---

# Internacionalização e acessibilidade {#internationalization-and-accessibility}

## Objetivo e pré-requisitos {#goal-and-prerequisites}

Adicione uma tela que continue compreensível nos idiomas disponíveis e utilizável por teclado, toque e tecnologia assistiva. Leia [camadas do frontend](frontend.md) e use a interface compartilhada existente. Os idiomas do aplicativo em execução e as edições publicadas da documentação são sistemas separados.

## Adicione conteúdo localizado {#add-localized-content}

O catálogo do aplicativo fica em `src/web/shared/i18n/`. O inglês é a alternativa tipada; os outros catálogos disponíveis carregam sob demanda. `activateLocale` carrega as mensagens escolhidas e atualiza `document.documentElement.lang`. Armazene uma preferência de idioma pelo store de idioma existente em vez de gravar outra chave no armazenamento local.

1. Adicione a chave semântica da mensagem ao catálogo em inglês e aos catálogos/módulos equivalentes disponíveis.
2. Mantenha IDs de API, caminhos de eventos e identificadores de recursos armazenados estáveis; traduza seus rótulos visíveis.
3. Use interpolação para texto variável e auxiliares compartilhados de internacionalização para valores de exibição.
4. Para descritores de plugins, use o contrato existente de texto localizado `{default,i18key}` e os catálogos mesclados pelo host. Nunca renderize strings traduzidas ou fornecidas por plugins como HTML.

## Preserve a semântica dos controles {#preserve-control-semantics}

Prefira `BaseTextField`, `BaseFormRow`, `BaseDialog`, abas e componentes de status. Um texto de exemplo no campo não substitui um rótulo acessível. Botões com ícones precisam de um nome localizado. A validação deve identificar o campo e expor o estado inválido; não comunique falhas apenas pela cor. Preserve retorno de foco do diálogo, comportamento de Escape, seleção pelo teclado e contornos visíveis de foco.

```sh
bun scripts/task.ts test web i18n
bun scripts/task.ts test web catalogs
bun scripts/task.ts test web BaseDialog
bun scripts/task.ts frontend-lint
```

Para revisão manual, percorra todo o fluxo com Tab, abra/feche o diálogo, troque de idioma enquanto ele estiver aberto e repita em largura estreita. Ações de status reveladas ao passar o ponteiro também devem aparecer com foco de teclado e continuar disponíveis por toque.

## Resultado esperado e status {#expected-result-and-status}

Tipagem de catálogos e verificações de paridade detectam chaves ausentes; controles compartilhados fornecem comportamento implementado de teclado e ARIA. Eles não constituem uma certificação geral de acessibilidade de toda tela composta. Rankings permanece oculto mesmo quando existem strings traduzidas.

## Recuperação {#recovery}

Se aparecer texto não traduzido, confira o carregamento sob demanda dos catálogos e a grafia exata da chave antes de adicionar alternativas em inglês nos componentes. Se o foco desaparecer, inspecione o controle que recebe atributos encaminhados e o alvo de retorno do diálogo. A [implementação i18n](https://github.com/RemakeLive/TikTools-app/blob/remake/src/web/shared/i18n/i18n.ts) e os testes de componentes definem o comportamento atual; [componentes](components/index.md) explica os pontos de entrada compartilhados.

## Detalhes de operação {#operational-details}

Detecção: `tiktok-live-locale` salvo → `navigator.languages` → inglês. `normalizeLocale` normaliza regiões e `jp` → `ja`. Códigos/regiões: `en/en-US`, `es/es-ES`, `pt/pt-BR`, `fr/fr-FR`, `zh/zh-CN`, `ja/ja-JP`; use formatCount/formatDate de `intl.ts`. `activateLocale` carrega mensagens/lang; `useLocaleStore().setLocale` também persiste e prepara preferências de melhor esforço. Use store nos ajustes. Inglês é fallback; zh/ja carregam mensagens host. Novo idioma exige supported-locales, loaders, catálogos/host, regiões, testes de preferências e chaves/placeholders/plurais/compilação e rotas docs/site. Preserve IDs/API e parâmetros.

Use tokens de espaço/tipo/controle/foco/camadas. Ponteiro grosso ou largura menor que 700px eleva controles a 44px; navegação muda abaixo de 900px e linhas abaixo de 600px independentemente. Movimento reduzido zera durações. Teste toque também em desktop largo. O app é escuro globalmente; override claro só vale para JSON.

Teclado: abas usam setas/Home/End com seleção automática; selects setas/Home/End/Enter e Escape cancela; menus devolvem foco ao acionador. Diálogos usam showModal nativo, mas `closable=false` bloqueia Escape e fechar desmonta conteúdo. Guarde rascunhos no proprietário e confira foco inicial/retorno. Botão ícone exige `label`; `hint`/tooltip explica, não nomeia. Tooltip aguarda 500ms em hover/foco, fecha com Escape e usa top layer do diálogo. Revise teclado/assistência reais; testes unitários não certificam tela inteira.
