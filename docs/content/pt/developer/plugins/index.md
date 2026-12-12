---
title: "Visão geral do desenvolvimento de plugins"
docId: "developer.plugins.index"
translationKey: "developer.plugins.index"
locale: "pt"
audience: "developer"
featureStatus: "available"
contentStatus: "reviewed"
sourceLocale: "en"
sourceRevision: "5ed65f856ca0a7899fb1cf2bac91489608bc6236b17b27b62bd6258c9ff90c3a"
translationRevision: "5de8b5bf1968158a70bc402a10d2cab13b603c855d36310751a3ec18674565bd"
order: 240
---

# Visão geral do desenvolvimento de plugins {#plugin-development-overview}

## Objetivo e pré-requisitos {#goal-and-prerequisites}

Escolha o menor limite de plugin que atenda à sua integração. O TikTools descobre pacotes de execução em raízes integradas, de usuário e de desenvolvimento; adicionar um pacote não exige recompilar um plugin pelo nome dentro do host. Use o devkit/SDK correspondente e um perfil privado de desenvolvimento antes de testar efeitos.

## Siga o caminho de autoria {#follow-the-authoring-path}

1. Comece pelo [guia inicial](quickstart.md) para gerar a estrutura, validar e compilar um pacote isolado.
2. Escolha um [ambiente de execução](runtimes.md) conforme dependências nativas e confiança, não apenas pela extensão do arquivo.
3. Declare [permissões e interface](permissions-ui.md) para que o host possa revisar efeitos e renderizar a configuração.
4. Use [empacotamento e registro](packaging-registry.md) para integridade, confiança no publicador e política de atualização.

A autoridade Rust de baixo nível é [`tiktools-plugin-api`](https://github.com/RemakeLive/tiktools-plugin-sdk/tree/88363b3eaad85ac45036e93b1074e9748df134b7/crates/tiktools-plugin-api): validação de manifestos, protocolo e contratos de interface. [`tiktools-plugin-sdk`](https://github.com/RemakeLive/tiktools-plugin-sdk/tree/88363b3eaad85ac45036e93b1074e9748df134b7/crates/tiktools-plugin-sdk) oferece a superfície Rust de autoria; `@tiktools/plugin-sdk` contém auxiliares TypeScript e o [esquema do editor](https://github.com/RemakeLive/tiktools-plugin-sdk/blob/f1ef687d26c1a41433be45c270fcdcf1f3952471/packages/plugin-sdk/plugin.schema.json). O carregamento do ambiente de execução pertence a `crates/tiktools-plugin-loader`, não ao frontend.

## Entenda as contribuições {#understand-contributions}

Uma ação solicita um efeito por um resultado tipado. Fontes de eventos publicam acionadores; observadores recebem envelopes de domínio estáveis `{topic,data}` com entrega limitada. Processadores adicionam evidências sem efeitos em `event.intel`, com prazos, mesclagem determinística e isolamento de integridade. Configurações/ações declarativas permitem ao host renderizar configurações comuns. Uma página personalizada compilada usa um broker restrito de plugins em seu próprio quadro/janela; seu script nunca se torna parte do runtime Vue principal.

Os modelos do manifesto contribuem documentos de regras prontos para uso, não efeitos executáveis. O host os valida e coloca em namespace, depois os expõe na galeria de modelos de automação apenas enquanto o plugin está instalado, ativado e disponível; desativar ou desinstalar remove-os do próximo snapshot. Use o mesmo contrato de texto localizado para títulos, descrições e textos de parâmetros de modelos para que o conteúdo da galeria siga o idioma da interface.

```sh
bun scripts/task.ts test bun packages
bun scripts/task.ts rust test -p tiktools-plugin-api --locked
```

Essas são verificações específicas do host/SDK, não validação de um pacote externo arbitrário.

## Resultado esperado e status {#expected-result-and-status}

Caminhos nativo, de processo, declarativo e `napi-vm` baseado em QuickJS estão implementados. WASM é uma opção de runtime sem mecanismo ativo de uso geral nas compilações normais. Integrações de exemplo ficam no [repositório plugins-example-tiktools](https://github.com/nglmercer/plugins-example-tiktools) separado; nomes de código em documentos antigos não as tornam recursos incluídos no produto.

## Recuperação {#recovery}

Para falha de descoberta, inspecione compatibilidade do manifesto, precedência das raízes, destino e caminho de entrada. Para uma intenção negada, inspecione capacidades declaradas e concedidas em vez de contornar o host. Uma inicialização incerta deve ser reconciliada antes da substituição. Limites nativos/de processo mantêm restrições de confiança do sistema operacional; o nome do runtime sozinho nunca estabelece uma sandbox.
