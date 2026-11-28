---
title: "Prepare overlays para o OBS"
docId: "user.overlays.index"
translationKey: "user.overlays.index"
locale: "pt"
audience: "user"
featureStatus: "available"
contentStatus: "reviewed"
sourceLocale: "en"
sourceRevision: "26bcb4d26dba7b2457a16f838ef827da815b07ebafea36dc5dcbb15f16969987"
translationRevision: "e50b31ce629084ca01f5d6a77bf331feb7af1432618ae179831b4ce4d338a27b"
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

1. **Escolha um widget.** Abra **Sobreposições**, leia o status do gateway e escolha seguidores, presentes, chat, compartilhamentos, assinaturas, curtidas ou ranking.
2. **Deixe-o legível.** Edite camadas, texto visível, cores, espaçamento e opções de avatar no inspetor de design. Verifique contraste e tamanho do texto na resolução real da sua transmissão.
3. **Inspecione a prévia.** Reproduza a prévia e revise o layout. Use Desfazer/Refazer para edições locais e depois **Salvar**. Trocar o tipo de widget com alterações não salvas solicita que você as descarte.

</DocSteps>

<DemoFrame scenario="overlays" locale="pt" panel="overlays" title="Experimente o editor de sobreposições" />

<DocSteps>

1. **Copie a fonte.** No painel de prévia/fonte, use o controle de cópia para obter a URL de fonte utilizável. A URL exibida mascara sua credencial; mantenha privada a URL copiada.
2. **Adicione-a ao OBS.** Crie uma fonte de navegador no OBS e cole a URL copiada. Mantenha o TikTools em execução e valide um evento relevante antes de depender dela durante uma transmissão.

</DocSteps>

O gateway padrão é `127.0.0.1:17452`. Uma URL de loopback se refere ao computador que executa a fonte de navegador, portanto copiá-la para outro computador não alcança esse host automaticamente. Widgets de ranking também precisam de um ID de ranking selecionado; consulte o [status dos rankings](../points/rankings.md).

## Use a biblioteca do Cloud {#use-the-cloud-library}

Quando o host expuser capacidades de overlays do Cloud, abra a biblioteca em Sobreposições. Navegue por designs locais ou **Meus overlays**, use o editor para criar um overlay do Cloud ou abra um ID existente e revise-o. O editor do Cloud aceita texto, campos ao vivo, imagens e dimensões de tela; envios de imagens usam seu fluxo separado. Salvar o design local e criar/revisar no Cloud são operações distintas.

A janela **Overlays Cloud** tem até quatro seções: **Biblioteca** (os designs integrados que você pode visualizar), **Meus overlays** (seus overlays do Cloud, ordenáveis por recentes ou por nome e abertos com **Abrir no editor**), **Imagens e pacotes** e **Editor Cloud**. As duas últimas aparecem somente quando o host as anuncia.

- **Imagens** envia um arquivo PNG, JPG ou WebP de 1 byte a 512 KiB e informa o ID da nova imagem com seu tamanho. No editor, um elemento **Adicionar imagem** usa esse ID, e **Usar a última imagem enviada** o preenche para você.
- **Verificação de pacote** recebe um ID de pacote e **Verificar** lista cada plugin, modelo, perfil ou overlay dele como Pronto, Ausente, Não instalável, Mudou desde que foi empacotado ou Sem registro ativo. Verificar não aplica nada. Se indicar que o pacote pode ser aplicado neste PC, **Aplicar pacote** o executa passo a passo; **Parar após esta etapa** o interrompe e **Progresso da aplicação** mostra cada passo como Aguardando, Em andamento, Concluído, Falhou, Ignorado ou Interrompido. Após uma interrupção, verifique antes de tentar de novo e depois use **Limpar este registro** para remover o log.
- No **Editor Cloud**, **Copiar URL do OBS** copia uma URL de fonte de navegador para o overlay do Cloud. Se o design for grande demais para uma URL, remova elementos ou encurte o texto. A URL de um overlay do Cloud e a URL do gateway local resolvem casos de recuperação diferentes, então confirme qual delas sua cena do OBS deve usar.

## Resultado esperado e status {#expected-result-and-status}

Designs locais, controles de gateway e fluxos do editor/biblioteca do Cloud condicionados às capacidades estão disponíveis. Um adaptador compartilhado **Changes** de overlays não está disponível nesta versão. Valide o design no OBS e confirme a saída real da LIVE no sistema operacional pretendido.

## Recuperação {#recovery}

Para saída ausente, verifique estado do gateway, recursos, credenciais, URL da fonte e tipo de evento selecionado. Para um conflito de revisão no Cloud, recarregue a revisão atual antes de editar novamente. Informe erros do gateway pelos [diagnósticos](../preferences/troubleshooting.md).

<DocCallout title="A URL da fonte contém uma credencial" tone="warning">

Nunca publique o token dela em capturas de tela nem em solicitações de suporte. Use a credencial do widget da URL de fonte gerada e verifique a recepção com um evento inofensivo na fonte do OBS pretendida.

</DocCallout>

## Detalhes de operação {#operational-details}

Instale o plugin Event Gateway separadamente, habilite-o e confirme que está em execução antes de adicionar fontes OBS ao vivo. O status do widget orienta a recuperação: missing → instalar; disabled → habilitar e conferir a disponibilidade; stopped → iniciar; credentialUnavailable → reiniciar o gateway uma vez; assetsMissing → reparar ou reconstruir seus assets de widgets empacotados; starting → tentar novamente em instantes; unreachable → inspecionar a porta e o serviço de loopback. Um status pronto ou uma prévia local não provam um evento real da LIVE nem a recepção no OBS.

<TourFrame id="overlay" locale="pt" title="Guia interativo: Overlays" />

<TourFrame id="overlayObs" locale="pt" title="Guia interativo: Overlay para o OBS" />
