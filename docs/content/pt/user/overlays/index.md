---
title: "Prepare overlays para o OBS"
docId: "user.overlays.index"
translationKey: "user.overlays.index"
locale: "pt"
audience: "user"
featureStatus: "available"
contentStatus: "reviewed"
sourceLocale: "en"
sourceRevision: "c2608142bd2ac49f50365f49d3582e49c24894023d05486cd43a3b6972094dfc"
translationRevision: "b20ca21176ca1c13534862e1a171fc3f611213108fdbbe75261f985307317829"
order: 10
---

# Prepare overlays para o OBS {#prepare-overlays-for-obs}

## Objetivo e pré-requisitos {#goal-and-prerequisites}

Projete um widget legível, inspecione sua prévia e conecte sua fonte de navegador ao OBS. Você precisa do TikTools em execução, da capacidade de gateway de overlays e do OBS no mesmo computador para o endereço de loopback padrão. A saída ao vivo também precisa do evento recebido relevante ou de uma fonte de ranking configurada.

<DocCallout title="Visualize o design primeiro" tone="tip">

Use o editor de exemplo para aprender os controles antes de configurar uma transmissão. A prévia fictícia ajuda a avaliar a aparência; ela não comprova a entrega real de eventos da LIVE nem a recepção no OBS.

</DocCallout>

## Projete e visualize {#design-and-preview}

<DocSteps>

1. **Escolha um documento de widget.** Abra **Sobreposições**, leia o status do gateway e escolha um documento, ou crie um a partir de um modelo inicial (seguidores, presentes, chat, compartilhamentos, assinaturas, curtidas, ranking ou revelação).
2. **Deixe-o legível.** Edite o modelo — HTML com classes Tailwind e valores como `{{name}}` ou `{{count}}` (os botões de inserção ajudam) — e as opções de comportamento (tempo visível, limites ou ranking). Verifique contraste e tamanho do texto na resolução real da sua transmissão.
3. **Inspecione a prévia e salve.** A prévia reproduz eventos de exemplo com o renderizador real. **Salvar** valida e compila o modelo; os problemas aparecem no painel. Trocar de documento com alterações não salvas solicita que você as descarte.

</DocSteps>

<DemoFrame scenario="overlays" locale="pt" panel="overlays" title="Experimente o editor de sobreposições" />

<DocSteps>

1. **Copie a fonte.** No painel de prévia/fonte, use o controle de cópia para obter a URL de fonte utilizável. A URL exibida mascara sua credencial; mantenha privada a URL copiada.
2. **Adicione-a ao OBS.** Crie uma fonte de navegador no OBS e cole a URL copiada. Mantenha o TikTools em execução e valide um evento relevante antes de depender dela durante uma transmissão.

</DocSteps>

O gateway padrão é `127.0.0.1:17452`. Uma URL de loopback se refere ao computador que executa a fonte de navegador, portanto copiá-la para outro computador não alcança esse host automaticamente. Widgets de ranking também precisam de um ID de ranking selecionado; consulte o [status dos rankings](../points/rankings.md).

## Backup na nuvem {#use-the-cloud-library}

A edição acontece sempre localmente. O botão **Fazer backup na nuvem** do editor salva uma cópia do código-fonte do documento (título, comportamento e modelo) como uma nova revisão na nuvem. A nuvem nunca edita nem executa modelos; ela apenas mantém backups que você pode restaurar em outro computador pela biblioteca do Cloud.

Restaurar um backup (de **Meus overlays** na biblioteca do Cloud, diretamente ou por um pacote) cria um novo documento local com o mesmo conteúdo. O host valida o modelo novamente ao restaurar, então um backup que não compila mais é reportado em vez de quebrar silenciosamente.

- **Imagens** envia um arquivo PNG, JPG ou WebP de 1 byte a 512 KiB e informa o ID da nova imagem com seu tamanho. No editor, um elemento **Adicionar imagem** usa esse ID, e **Usar a última imagem enviada** o preenche para você.
- **Verificação de pacote** recebe um ID de pacote e **Verificar** lista cada plugin, modelo, perfil ou overlay dele como Pronto, Ausente, Não instalável, Mudou desde que foi empacotado ou Sem registro ativo. Verificar não aplica nada. Se indicar que o pacote pode ser aplicado neste PC, **Aplicar pacote** o executa passo a passo; **Parar após esta etapa** o interrompe e **Progresso da aplicação** mostra cada passo como Aguardando, Em andamento, Concluído, Falhou, Ignorado ou Interrompido. Após uma interrupção, verifique antes de tentar de novo e depois use **Limpar este registro** para remover o log.
- **Fazer backup** copia apenas o código-fonte do documento. As imagens nos modelos são imagens dinâmicas do evento (arte de presentes e avatares), então não há mais nada para enviar.

## Resultado esperado e status {#expected-result-and-status}

Documentos locais, controles de gateway e backups do Cloud condicionados às capacidades estão disponíveis. Valide o widget no OBS e confirme a saída real da LIVE no sistema operacional pretendido.

## Recuperação {#recovery}

Para saída ausente, verifique estado do gateway, credenciais, URL da fonte e documento selecionado. Se a prévia estiver em branco, salve o documento novamente para o host recompilá-lo. Informe erros do gateway pelos [diagnósticos](../preferences/troubleshooting.md).

<DocCallout title="A URL da fonte contém uma credencial" tone="warning">

Nunca publique o token dela em capturas de tela nem em solicitações de suporte. Use a credencial do widget da URL de fonte gerada e verifique a recepção com um evento inofensivo na fonte do OBS pretendida.

</DocCallout>

## Detalhes de operação {#operational-details}

Instale o plugin Event Gateway separadamente, habilite-o e confirme que está em execução antes de adicionar fontes OBS ao vivo. O status do widget orienta a recuperação: missing → instalar; disabled → habilitar e conferir a disponibilidade; stopped → iniciar; credentialUnavailable → reiniciar o gateway uma vez; assetsMissing → reparar ou reconstruir seus assets de widgets empacotados; starting → tentar novamente em instantes; unreachable → inspecionar a porta e o serviço de loopback. Um status pronto ou uma prévia local não provam um evento real da LIVE nem a recepção no OBS.

<TourFrame id="overlay" locale="pt" title="Guia interativo: Overlays" />

<TourFrame id="overlayObs" locale="pt" title="Guia interativo: Overlay para o OBS" />
