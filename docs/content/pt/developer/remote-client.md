---
title: "Clientes remotos e recuperação"
docId: "developer.remote-client"
translationKey: "developer.remote-client"
locale: "pt"
audience: "developer"
featureStatus: "experimental"
contentStatus: "reviewed"
sourceLocale: "en"
sourceRevision: "bf7ec29cb7f2d62e4f376ffa5ed22c815258937b6ccd34a4804a491803078f41"
translationRevision: "f9da6b0da76ccd3fd5ead149e2a29440cb36c9835d797d0926b46b045d47d65a"
order: 90
---

# Clientes remotos e recuperação {#remote-clients-and-recovery}

## Objetivo e pré-requisitos {#goal-and-prerequisites}

Controle um host a partir de outro dispositivo sem criar um núcleo LIVE local. O controle remoto não é compilado no host nem na CLI: é o plugin instalável `tiktools.remote-control`, que possui seu relay WSS e chega ao host somente pelo canal `host.call`, restrito por capacidades. Você precisa do login no Cloud no host, do plugin instalado e ativado e de um convite de equipe aprovado pelo proprietário (veja [colaboração](collaboration.md) para as permissões e [transportes](transports.md) para as outras rotas).

Os comandos `tiktools remote inspect|pair`, as opções `--remote-profile` e `--fingerprint`, os arquivos de perfil, o recurso `remote-profiles` do SDK e o auxiliar `RecoveryStream` não existem mais. `tiktools-desktop --controller` e `--remote-profile` são recusados na inicialização com uma mensagem que aponta para o plugin.

## Inicie o gateway do plugin {#start-the-plugin-gateway}

A implementação de referência é [`examples/plugin-remote`](https://github.com/RemakeLive/TikTools-app/tree/remake/examples/plugin-remote). É um exemplo, não um plugin empacotado: o pacote de produção é construído a partir do repositório externo de plugins. Seu manifesto oferece quatro ações, e a CLI pode executá-las quando o plugin está instalado e iniciado:

```sh
tiktools plugin start tiktools.remote-control
tiktools plugin action tiktools.remote-control.test --live
tiktools plugin tiktools.remote-control start --params '{"hostId":"HOST_ID","deviceId":"DEVICE_ID"}'
tiktools plugin action tiktools.remote-control.status
tiktools plugin tiktools.remote-control stop
```

`test` verifica o canal com o host, `start` abre o relay para um host e um dispositivo pareados, `stop` o fecha e `status` informa `running` ou `stopped`. As mesmas ações são botões na página **Remote Control** do plugin. Substitua `HOST_ID` e `DEVICE_ID` pelos identificadores exibidos depois de registrar o host e o controlador.

## Como o exemplo se autentica {#how-the-example-authenticates}

O plugin nunca recebe um token de portador, um identificador `ControlApi`, cookies nem configurações brutas. Ele pede duas coisas ao host por meio de `host.call`:

1. `cloud.status` retorna a origem do Cloud, que não é secreta.
2. `remote.controller.ticket` retorna um ticket de relay de curta duração e uso único, que o host emite com sua própria sessão do Cloud.

Com isso, abre `/api/v3/remote/socket`, envia o ticket, aguarda um quadro `ready` com o papel `controller` e encaminha cada quadro `command` admitido para `remote.command.dispatch`. O host controla expiração, revisão de política e identidade, então um plugin não consegue forjar a autorização de um controlador. Apenas uma lista fechada de operações de leitura é despachada (status de LIVE, leituras de workflows, automações e competições, e informações e ranking de pontos); qualquer outra é recusada. Pareamento e permissões são gerenciados com `remote.pair.list`, `remote.grant.list` e `remote.grant.revoke`. Uma conexão de relay prova apenas o transporte, nunca autoridade RPC.

## Preserve a identidade do comando {#preserve-command-identity}

Leia um recurso com metadados antes de uma mutação compatível. Guarde sua revisão base, instância do host e ID durável de comando. Se a conexão desaparecer após o envio, consulte `collaboration.commands.get` com o ID original. Um recibo é histórico; atualize o recurso separadamente. Desativar/excluir fluxos, ajustar pontos e rascunhos de automação desativados sob autoria do criador têm contratos e concessões diferentes.

## Resultado esperado e status {#expected-result-and-status}

O controle remoto é experimental. Iniciar o relay, concluir o pareamento ou ter um link pronto não autoriza edições arbitrárias: o plugin recebe uma sessão nova, estreita e de duração limitada a cada chamada. As leituras remotas de automações expõem resumos fechados, nunca código editável; habilitar/disparar remotamente e a adoção pelo proprietário local continuam separados. O desktop não tem, nesta versão, janela de controlador nem diário vinculado a perfil.

## Recupere {#recover}

Em uma lacuna de sequência, use o caminho negociado de snapshot/retomada da assinatura e limpe as projeções privadas quando a identidade mudar. Não reproduza mutações de negócio automaticamente após reconectar. Se o socket do relay fechar, o plugin registra o motivo e mantém seu runtime até você executar `stop`; execute `stop` e depois `start` novamente, o que solicita um novo ticket. A aceitação real entre vários PCs deve ser relatada separadamente dos testes em loopback.

## Detalhes de operação {#operational-details}

Aplique cada evento confiável à captura/projeção correspondente antes de `acknowledge`; confirmar antes perde evidências de recuperação. Retome apenas com a mesma instância, assinatura, sessão e permissão. Lacuna, contexto alterado, cursor rejeitado ou fechamento do navegador por gap exige novas capturas autorizadas e outra assinatura. Não repita mutações pelo histórico. Use a [receita de metadados/ID original](control-api.md#operational-details) para escritas incertas.

O `event` local contém `{topic,data?}`; variantes unitárias podem omitir dados. Em remoto `event.params` é ReliableEvent com sequência textual, ID, versão do recurso e ator. `event.gap` é outro método. Os exemplos são ilustrativos, não replay durável de efeitos perdidos.

```json
{"jsonrpc":"2.0","method":"event","params":{"topic":"live.status","data":{}}}
{"jsonrpc":"2.0","method":"event","params":{"topic":"workflow.changed","data":{},"hostInstanceId":"h1","subscriptionId":"s1","sequence":"7","eventId":"e7","resource":{"kind":"workflow","id":"docs-example","scope":"host","revision":"2"},"actor":{"principalId":"owner"}}}
{"jsonrpc":"2.0","method":"event.gap","params":{"lost":3,"resync":true}}
```

## Operações de linha de comando {#command-line-operations}

Cada operação deste guia também está disponível na CLI — offline, scriptável e apta para agentes. As linhas de uso são sintaxe do parser e permanecem em inglês em todos os idiomas.

<!--@include: ../../../.generated/cli-domain-web.pt.md-->

Consulte a [referência completa de comandos](cli.md) para as convenções, a saída JSON e os marcadores de operações destrutivas.
