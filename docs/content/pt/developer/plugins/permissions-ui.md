---
title: "Permissões de plugins e interface isolada"
docId: "developer.plugins.permissions-ui"
translationKey: "developer.plugins.permissions-ui"
locale: "pt"
audience: "developer"
featureStatus: "available"
contentStatus: "reviewed"
sourceLocale: "en"
sourceRevision: "23053eca12109a6827e3483d3025ee8fba955eb548f9c04b654a30699999e918"
translationRevision: "ceed554c9c9be60758e2adeca5d1379527eee11a9bc88ebc47449c802465f3c7"
order: 270
---

# Permissões de plugins e interface isolada {#plugin-permissions-and-isolated-ui}

## Objetivo e pré-requisitos {#goal-and-prerequisites}

Exponha configuração e efeitos intencionais do host sem importar scripts de plugins para o aplicativo principal. Use um manifesto validado, o pacote SDK/interface de plugins correspondente e um host privado de teste. Leia [confiança de execução](runtimes.md): uma capacidade de manifesto não é uma sandbox do sistema operacional para bibliotecas nativas ou executáveis de processo.

## Declare uma contribuição restrita {#declare-a-narrow-contribution}

Descreva campos de ações/configurações por esquemas JSON e dicas de interface do manifesto. Páginas declarativas simples renderizam componentes confiáveis do host. `events.publish` condiciona intenções de eventos; áudio do host também exige a capacidade `audio.play` e a permissão `audio.output`. Confira o [esquema canônico do manifesto](https://github.com/RemakeLive/tiktools-plugin-sdk/blob/82a3c04aa61cc253754048f8033738118366a6e9/packages/plugin-sdk/plugin.schema.json) e o analisador Rust em vez de copiar uma lista exaustiva de permissões para a documentação.

Páginas declarativas podem incluir `recipes.css`; o instalador compila essas regras com o mesmo pipeline de utilitários e limita cada seletor à subárvore da página. Os nós são dados e não têm atributo `class`: atribua uma `key` estável ao nó e use o identificador renderizado `[data-plugin-node="key"]`, compondo utilitários com `@apply`. Como essa folha entra no documento privilegiado do host, cargas externas e CSS global do documento como `@keyframes`, `@font-face`, `@property` e `@layer` são rejeitados em vez de executados.

Processadores exigem sua contribuição de enriquecimento declarada e retornam anotações/visualizações/registros sem efeitos. Observadores de domínio exigem `events.subscribe` e recebem um envelope estável por entrega limitada, não o enum interno de eventos Rust nem identificadores arbitrários de transporte.

## Crie uma página personalizada isolada {#build-an-isolated-custom-page}

Um `ui` de manifesto com `apiVersion:1` e `mode:"webview"` aponta para uma entrada HTML confinada em `ui/`. O modelo `webview-ui` usa componentes Vue de arquivo único compilados na instalação, sem etapa de build JavaScript. O aplicativo principal hospeda um quadro de origem opaca com scripts habilitados; janelas destacadas opcionais usam um broker nativo restrito. Scripts personalizados nunca executam dentro do runtime Vue principal.

Componentes de arquivo único podem importar helpers `.js` e `.ts` relativos dentro de `ui/`. O instalador copia helpers alcançáveis para `__tiktools/sfc/`, remove tipos TypeScript com o mesmo compilador e reescreve imports estáticos, reexports e imports dinâmicos. Arquivos sem extensão e módulos `index` são resolvidos; um especificador `.js` explícito também pode nomear um arquivo `.ts` irmão quando o `.js` não existe. Somente os módulos internos aprovados `@tiktools/plugin-ui`, `/tour`, `/icons`, `/kit`, `/guides` e `/jsx-runtime` resolvem como imports de pacotes. Código de renderização TypeScript JSX/TSX é convertido em chamadas do runtime Vue durante a instalação. Outros imports de pacotes, imports de recursos, sufixos de consulta/fragmento e arquivos fora de `ui/` estão fora do contrato sem build: um componente que os referencia é ignorado com um aviso de instalação em vez de ser armazenado como uma página quebrada.

```ts
import { createBrokerClient } from '@tiktools/plugin-ui';

const broker = createBrokerClient();
const settings = await broker.getSettings();
const stop = broker.subscribe('plugin.settings-changed', () => location.reload());
window.addEventListener('pagehide', stop, { once: true });
```

O host fornece a identidade do plugin. O cliente não pode escolher outro ID de plugin. Métodos do broker são limitados às próprias configurações/ações/opções/eventos mais idioma/tema. Uma página aberta sem broker falha explicitamente. Executar uma ação por uma página é um efeito real, mesmo que o botão diga teste.

## Resultado esperado e status {#expected-result-and-status}

Renderização declarativa, quadros incorporados e janelas nativas destacadas têm contratos e testes implementados. CORS/CSP, vínculo com a janela de origem e listas de permissões do broker nativo aplicam conjuntamente o limite; Shadow DOM não o faz. A propriedade IPC não configurável do WebKitGTK não precisa ser excluída porque o próprio manipulador nativo é restrito.

## Recupere e verifique {#recover-and-verify}

Para um quadro em branco, inspecione caminhos de recursos, CSP e CORS de origem opaca antes de flexibilizar a política. Para `broker unavailable`, verifique o contexto de hospedagem. Execute `bun scripts/task.ts test bun plugin-ui` e `bun scripts/task.ts test web plugin-webview-host`. O [pacote broker](https://github.com/RemakeLive/tiktools-plugin-sdk/blob/82a3c04aa61cc253754048f8033738118366a6e9/packages/plugin-ui/src/broker.ts) define o comportamento de envelope/versão e a semântica de desmontagem.

## Detalhes de operação {#operational-details}

Processadores de evidência precisam de `processorTypes` e capacidade `events.enrich`; processadores de decisão usam `stage: "decision"` e a capacidade `events.decide`. Pacotes declarativos são ignorados porque não executam código de processamento. Instale/habilite o pacote e confira prontidão antes da amostra. Use o manifesto TextIntel e `Plugin::enrich` do SDK como referência, não manifesto apenas declarativo. Veja [a receita operacional](../automations.md#operational-details).

Chamadas com promessa falham sem broker, mas `subscribe` em página superior retorna uma função vazia e erros de assinatura iframe são ignorados. Confira `broker.transport()` e uma chamada como `getSettings()`, mostrando rejeições; assinatura não comprova conexão. Verifique isolamento com o comando exato abaixo.

```sh
bun scripts/task.ts test web plugin-webview-host
```

```ts
const broker = createBrokerClient();
console.log(broker.transport());
await broker.getSettings();
```

```json
{"capabilities":["events.enrich"],"processorTypes":[{"id":"acme.analyze","title":{"default":"Analyze"},"eventTypes":["tiktok.chat"],"stage":"evidence","timeoutMs":250,"failureMode":"pass-through","inputs":[{"path":"event.data.comment","role":"message"}]}]}
```
