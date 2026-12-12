---
title: "Instale no Windows ou Linux"
docId: "user.start.installation"
translationKey: "user.start.installation"
locale: "pt"
audience: "user"
featureStatus: "available"
contentStatus: "reviewed"
sourceLocale: "en"
sourceRevision: "19d14a5e483ba63a791e63993623bd370d97160d0cd704e6547f6c765b204df9"
translationRevision: "cb86c228b1d4a3ac40cb54b04b0967cf8847acae24483d5cead66774ad3b2e78"
order: 20
---

# Instale no Windows ou Linux {#install-windows-or-linux}

## Objetivo e pré-requisitos {#goal-and-prerequisites}

Instale um pacote de desktop publicado sem configurar um compilador. Baixe das [versões no GitHub](https://github.com/RemakeLive/TikTools-app/releases) do projeto e siga as instruções do seu sistema operacional.

<DocRequirements title="Antes de começar">

- Confira os [requisitos do sistema](requirements.md) e escolha um pacote compatível com seu computador.
- Feche qualquer instância aberta do TikTools antes de substituir o aplicativo.
- Leia as notas da versão e mantenha o `SHA256SUMS.txt` da versão à mão para verificar o download.
- Antes de tentar outra versão, faça backup do diretório de dados com o aplicativo parado.

</DocRequirements>

## Escolha um pacote {#choose-a-package}

<DocTabs label="Escolha seu sistema">

<template #windows>

Escolha o **`installer.exe`** x86_64 para uma instalação NSIS por usuário. O aplicativo de desktop exige **WebView2**; instale-o se o instalador solicitar.

Use o pacote **ZIP** para um diretório portátil. Extraia o arquivo inteiro e mantenha juntos o executável, `web/` e todos os outros recursos do pacote.

[Siga as instruções para Windows](#windows)

</template>

<template #linux>

Escolha **`installer.AppImage`** para uma imagem executável portátil em um desktop Linux compatível, **`installer.deb`** para instalar por um gerenciador de pacotes Debian/Ubuntu, ou **TAR.GZ** para um diretório portátil com o executável e seus recursos.

O AppImage precisa de permissão de execução. O DEB usa seu gerenciador de pacotes para resolver as dependências de execução. Extraia o diretório TAR.GZ inteiro e mantenha juntos todos os recursos do pacote.

[Siga as instruções para Linux](#linux)

</template>

</DocTabs>

Verifique se a versão é estável ou preliminar. Versões preliminares são candidatas para depuração, não promessas automáticas de compatibilidade em produção. Use o `SHA256SUMS.txt` da versão para conferir os bytes baixados antes de substituir uma instalação existente.

## Windows {#windows}

<DocSteps>

1. Baixe o instalador x86_64 e verifique sua soma de verificação.
2. Execute o instalador na conta de usuário que usará o TikTools. Instale o WebView2 se solicitado.
3. Inicie o TikTools. Abra **Configurações → Geral** para selecionar o idioma da interface.
4. Para um ZIP portátil, extraia o diretório inteiro. Mantenha `web/` e os outros recursos do pacote ao lado do executável; não execute apenas uma cópia do EXE.

</DocSteps>

## Linux {#linux}

<DocSteps>

1. Baixe o AppImage, DEB ou arquivo portátil correspondente e verifique sua soma de verificação.
2. Para AppImage, permita a execução no gerenciador de arquivos ou execute `chmod +x` no arquivo baixado e depois abra-o.
3. Para DEB, instale pelo gerenciador de pacotes do sistema para resolver as dependências de execução.
4. Para TAR.GZ, extraia o diretório completo e inicie seu executável de desktop com os recursos do pacote intactos.

</DocSteps>

## Resultado esperado {#expected-result}

O TikTools abre offline. Os dados ficam separados da instalação, normalmente em `%LOCALAPPDATA%/TikTools` no Windows ou `~/.local/share/TikTools` no Linux.

## Recuperação {#recovery}

Se o pacote falhar antes de mostrar uma janela, verifique os diagnósticos e erros de bibliotecas ausentes antes de modificar configurações de conta ou migração. Faça backup do diretório de dados com o aplicativo parado antes de tentar outra versão. Reinstalar um executável antigo não reverte migrações do banco de dados. Continue com [sua primeira LIVE](first-live.md) ou com as [atualizações](updates.md).

## Detalhes de operação {#operational-details}

Se a janela nunca abrir, use o log nativo `tiktools.log`: Windows `%LOCALAPPDATA%/TikTools/logs`, Linux `${XDG_DATA_HOME:-~/.local/share}/TikTools/logs`, a menos que `TIKTOOLS_HOME` ou `TIKTOOLS_LOG_DIR` alterem o local. A inicialização do registro pode falhar antes de existir um arquivo. Preserve qualquer erro do terminal e confira [retenção e privacidade de diagnósticos](preferences/troubleshooting.md#operational-details) antes de compartilhar.
