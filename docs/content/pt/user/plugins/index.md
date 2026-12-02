---
title: "Instale e gerencie plugins"
docId: "user.plugins.index"
translationKey: "user.plugins.index"
locale: "pt"
audience: "user"
featureStatus: "available"
contentStatus: "reviewed"
sourceLocale: "en"
sourceRevision: "246a3f2c83ff7f630106422ad5d597148417ea3a4e930a1dbefa9b96d1591fea"
translationRevision: "03ae2cc6aac2b05ce0f699ceba440337cc7315a94e2c21acd0ce67daf6ba841b"
order: 10
---

# Instale e gerencie plugins {#install-and-manage-plugins}

## Objetivo e pré-requisitos {#goal-and-prerequisites}

Adicione uma integração, revise o acesso solicitado e confirme que suas ações podem ser usadas. Você precisa de um pacote de desktop compatível com o sistema operacional, a arquitetura e a versão de host do plugin. Operações de catálogo remoto e download exigem acesso à rede; alguns serviços baseados em conta também exigem [login no Cloud](../cloud/account.md).

## Revise antes de ativar {#review-before-enabling}

1. Abra **Plugins** e inspecione Installed, Explore ou Updates. Explore solicita apenas itens de plugins. Encontre modelos de automação e perfis em [Automations](../automations/templates.md).
2. Selecione um plugin para inspecionar descrição, versão, compatibilidade e ambiente de execução. Confira o publicador e as capacidades ou permissões solicitadas, em vez de confiar apenas em um nome de exibição conhecido.
3. Use o fluxo de instalação para inspecionar a prévia do pacote. Revise a versão exata, informações de assinatura, acesso solicitado e alterações em relação à versão instalada antes de confirmar a instalação.
4. Aguarde o resultado da tarefa do pacote. Baixar, instalar e ativar são etapas distintas; um cartão de catálogo sozinho não significa que o ambiente de execução está pronto.
5. Abra o painel Settings ou Connection do plugin. Forneça o endereço do serviço e as credenciais apenas nos campos destinados a isso. Use uma verificação de conexão declarada quando disponível.
6. Ative o plugin e confira se seus tipos de ação ou páginas aparecem. Crie uma [regra de registro](../automations/first-rule.md) com escopo restrito antes de associar uma ação externa poderosa.

Plugins podem executar código nativo ou processos separados. Um limite de processo pode isolar uma falha, mas não é uma sandbox do sistema operacional. Instale software de publicadores em quem confia. Uma assinatura válida identifica a procedência revisada do pacote; não torna todo efeito adequado ao seu fluxo.

## Escolher como os plugins são atualizados {#choose-how-plugins-update}

O comportamento de atualização tem dois níveis. Para todos os plugins, abra **Plugins**, depois o menu de ferramentas do catálogo e **Preferências**:

- **Canal** seleciona versões **Estável** ou **Beta**.
- **Atualizações automáticas** é uma destas opções: **Nunca verificar**, **Avisar-me**, **Instalar correções automaticamente** ou **Instalar correções e recursos automaticamente**.
- **Verificar a cada** define o intervalo, de 1 a 168 horas.
- **Permitir instalação de pacote local** permite instalar um arquivo `.plugin` do disco.

Para mudar os padrões de um plugin instalado de um registro, abra seus detalhes, vá a **Versões** e altere seu próprio canal e sua configuração de atualização automática, ou selecione **Manter esta versão (fixar)** para que ele não avance. Os mesmos controles existem como `tiktools plugin policy`, `plugin pin` e `plugin unpin`. Uma atualização que exige novas permissões ou uma nova versão principal sempre aguarda sua revisão, qualquer que seja a configuração.

## Conexões com servidores e webhooks do Cloud {#server-connections-and-cloud-webhooks}

Plugins que falam com um serviço externo guardam o endereço e as credenciais dele no painel **Conexões com servidores** de **Connections**. Selecione um servidor para editar suas configurações e executar seu teste de conexão.

Quando o host anuncia as integrações do Cloud, uma área **Webhooks** aparece ao lado de **Servidores**. Ela permite que um serviço externo envie eventos para sua conta:

1. Digite um nome de conexão de 1 a 120 caracteres e selecione **Criar webhook**.
2. Copie agora o endereço de entrega e o segredo de assinatura. O segredo é exibido uma única vez: use **Copiar segredo**, guarde-o onde o serviço externo guarda seus segredos de assinatura e selecione **Concluir**.
3. Cada conexão mostra se está **Ativa** ou **Revogada**. **Eventos** lista as entregas recentes recebidas e **Desconectar** (seguido de **Confirmar desconexão**) a revoga.

Webhooks exigem [login no Cloud](../cloud/account.md) e são separados das configurações de servidor dos plugins e da sua conexão com o TikTok.

## Plugins que você pode encontrar {#plugins-you-may-find}

Estes plugins opcionais são publicados no repositório de plugins separado. O que o Explore realmente oferece depende do registro que você usa, então confira antes a versão e o acesso solicitado.

| Plugin | O que faz | Notas de configuração |
| --- | --- | --- |
| Hotkeys (`hotkeys`) | Publica eventos de atalhos globais e sequências de teclas (`hotkey.pressed`) que as automações podem usar como gatilho, e informa a saúde do ouvinte como `hotkey.status`. | Somente desktop. Usa um addon nativo, então revise seu nível de confiança antes de ativá-lo. |
| Minecraft Server (`minecraft.server`) | Controla um servidor local de Minecraft pelo mod CommandAPI: dar itens, gerar mobs, aplicar efeitos, mudar o clima, enviar mensagens e executar comandos. | Defina a **Server URL**; a porta muda a cada início do Minecraft, a menos que você a fixe no jogo. Não há sonda de conexão, então use um teste de ação. |
| PEAK Game (`peak.game`) | Controla o PEAK pela PEAKapi local: gera itens, entidades e perigos e remove o que a API criou. | Inicie o PEAK uma vez com BepInEx e PEAKapi e depois use **Connect automatically** na página de conexão para importar o token. |
| R.E.P.O. Game (`repo.game`) | Controla o R.E.P.O. pela API REST local: gera inimigos, itens, valiosos e melhorias, cura ou revive um jogador e remove os inimigos gerados pela API. | Inicie o R.E.P.O. uma vez com REPOapi e depois use **Connect automatically** na página de conexão. |
| Sonora (`sonora`) | Controla um player Sonora em execução: buscar e tocar, buscar e enfileirar, tocar, pausar, próxima e anterior. | Deixe o caminho do socket vazio para usar o socket de controle padrão do player. |
| Text Intelligence (`textintel`) | Processador de pré-filtro que analisa comentários do chat e nomes de espectadores com um motor local antes de os filtros de automação serem executados. As anotações aparecem em `event.intel` e os campos originais nunca são alterados. | Escolha o que analisar nas configurações. Se a análise falhar, o evento original passa sem alteração. |

## Resultado esperado e status {#expected-result-and-status}

Revisão de pacotes, tarefas de instalação, preferências de plugins e gerenciamento de versões estão disponíveis. As ações reais dependem do manifesto instalado, das capacidades do host e do serviço externo. Processadores de eventos têm seu próprio painel e podem adicionar campos opcionais de análise aos eventos; os campos brutos permanecem distintos.

## Recuperação {#recovery}

Para uma falha de instalação, leia o erro da tarefa para problemas de compatibilidade, assinatura, ambiente de execução ou download. Não enfraqueça a verificação apenas para eliminar um erro. Se uma atualização causar problemas, inspecione as versões mantidas e use a reversão quando disponível. Revise automações dependentes antes de desativar ou desinstalar um plugin. Mantenha [backups](../preferences/backups.md) dos dados e configurações de plugins antes de removê-los.

<TourFrame id="plugin" locale="pt" title="Demonstração: plugins" />

## Operações de linha de comando {#command-line-operations}

Cada operação deste guia também está disponível na CLI — offline, scriptável e apta para agentes. As linhas de uso são sintaxe do parser e permanecem em inglês em todos os idiomas.

<!--@include: ../../../../.generated/cli-domain-plugin.pt.md-->

<!--@include: ../../../../.generated/cli-domain-registry.pt.md-->

<!--@include: ../../../../.generated/cli-domain-processor.pt.md-->

Consulte a [referência completa de comandos](../../developer/cli.md) para as convenções, a saída JSON e os marcadores de operações destrutivas.

<TourFrame id="pluginSetup" locale="pt" title="Guia interativo: Configurar um plugin" />
