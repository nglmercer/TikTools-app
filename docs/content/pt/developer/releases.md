---
title: "Lançamentos, pacotes e controles do atualizador"
docId: "developer.releases"
translationKey: "developer.releases"
locale: "pt"
audience: "developer"
featureStatus: "experimental"
contentStatus: "reviewed"
sourceLocale: "en"
sourceRevision: "4ec10e10e6da33db78109261f3d54569ef1f6fb0a2c00680b5ab7f9deb7d27d0"
translationRevision: "464d074b1ac69754feb7ed9cbe6371085be9547cfe46efcf5c41ce21f3bbca49"
order: 220
---

# Lançamentos, pacotes e controles do atualizador {#releases-packages-and-updater-gates}

## Objetivo e pré-requisitos {#goal-and-prerequisites}

Prepare um artefato de lançamento revisável e diferencie downloads verificados de instalação automática. Este é um fluxo de mantenedor que exige as ferramentas de plataforma adequadas e material de assinatura protegido. Contribuidores comuns podem inspecionar empacotamento e verificações de versão sem publicar nem criar uma tag de lançamento.

## Prepare artefatos consistentes {#prepare-consistent-artifacts}

`package.json`, `Cargo.toml` do workspace e `Cargo.lock` compartilham a versão do aplicativo. Use o executor de tarefas em vez de editar uma versão isoladamente:

```sh
bun scripts/task.ts version check
bun scripts/task.ts frontend-build
bun scripts/task.ts rust build -p tiktools-desktop --release --locked
```

Uma mudança intencional de versão por um mantenedor usa `bun scripts/task.ts version bump v4.2.3` com a próxima versão selecionada. A compilação completa também cria recursos de widgets. O empacotamento de lançamento coloca o executável nativo ao lado de `web/index.html` e publica somas de verificação. Os fluxos de instaladores também compilam NSIS, DEB e AppImage e verificam seus recursos contra a preparação portátil. Pacotes de plugins continuam sendo instalações de runtime separadas.

A documentação pública renderiza os cartões de lançamento a partir de `docs/experience/releases.json`. Atualize essa captura explicitamente depois de publicar:

```sh
bun scripts/refresh-docs-releases.ts
```

Este comando lê os lançamentos publicados na API do GitHub, mantém os arquivos realmente enviados e registra a data de verificação exibida nos cartões. As compilações usam a captura versionada offline; elas não buscam dados de lançamento do GitHub. Revise a captura alterada, incluindo nomes de arquivos de plataforma, canais de lançamento e URLs de download, antes de fazer o commit. Uma tag de código-fonte sozinha não deve criar um link de instalador, e a captura não habilita nem verifica a instalação pelo atualizador.

## Revise a confiança do atualizador {#review-updater-trust}

`tiktools-app-update` usa metadados de canal assinados e bytes de pacote assinados. Chave pública confiável, habilitação de feed e recursos publicados verificados são requisitos independentes. Somas SHA256 de pacotes sozinhas não habilitam o atualizador do aplicativo. Mantenha chaves de atualização do aplicativo distintas das chaves de publicadores de plugins.

O host limita downloads e redirecionamentos, e o encaminhamento de instalação deve aguardar o encerramento seguro do núcleo/WebView. A instalação AppImage também exige `TIKTOOLS_APP_UPDATE_INSTALL_ENABLED=1` na compilação. NSIS precisa de seu próprio controle `TIKTOOLS_APP_UPDATE_NSIS_ENABLED=1`. Código existente e um teste unitário de assinatura não justificam habilitar nenhum dos dois controles nas compilações de lançamento.

## Resultado esperado e status {#expected-result-and-status}

Empacotamento portátil e ferramentas de instaladores de plataforma estão implementados. Verificações/downloads dependem de provisionamento; substituição automática e reinício continuam experimentais. Layouts Linux desconhecidos/extraídos recorrem à instalação manual. Um instalador NSIS iniciado não permite que o processo antigo, ao encerrar, informe o sucesso do instalador.

## Verifique e recupere {#verify-and-recover}

Execute `bun scripts/task.ts rust test -p tiktools-app-update --locked` para os dados locais de teste de protocolo/assinatura. A aceitação real de atualização, falha, preservação de perfil e reinício precisa de instalações compatíveis descartáveis. Mantenha o artefato verificado anterior disponível; uma publicação interrompida de feed/arquivo auxiliar deve falhar de forma segura. Não reative o encaminhamento enquanto o encerramento de plugins permanecer incerto. O [fluxo de lançamento](https://github.com/RemakeLive/TikTools-app/blob/remake/.github/workflows/release.yml) e o código do atualizador definem os controles atuais; planos históricos de lançamento não são uma lista de implantação.

## Detalhes de operação {#operational-details}

O empacotamento portátil local exige versões coincidentes de fonte/manifestos/binário, widgets/web construídos e o executável desktop release. O exemplo usa a versão atual do código-fonte; troque a tag ao mudar de versão intencionalmente. `package` valida o executável e o layout do arquivo e grava `release/TikTools-<version>-<platform>.tar.gz` (Linux) ou `.zip` (Windows). `RELEASE_BINARY` pode selecionar um binário explícito. No Windows, use atribuições de ambiente nativas do PowerShell e `windows-x86_64`. O empacotamento de instaladores exige, além disso, as dependências da plataforma e o cargo-packager fixado do fluxo de lançamento, e depois `bun scripts/package-installers.ts` com a mesma tag/plataforma. O empacotamento portátil sozinho não produz NSIS/DEB/AppImage.

Conjunção compilada do atualizador: as verificações exigem `TIKTOOLS_APP_UPDATE_FEED_ENABLED=1` E uma `TIKTOOLS_APP_UPDATE_PUBLIC_KEY` válida; a instalação AppImage também exige `TIKTOOLS_APP_UPDATE_INSTALL_ENABLED=1` E uma origem suportada detectada; NSIS exige ainda `TIKTOOLS_APP_UPDATE_NSIS_ENABLED=1`. Esses são valores de compilação. O fluxo de lançamento converte a variável de repositório `TIKTOOLS_UPDATE_PUBLIC_KEY` na chave de compilação/controle do feed, e as variáveis de repositório `TIKTOOLS_UPDATE_INSTALL_ENABLED` e `TIKTOOLS_UPDATE_NSIS_ENABLED` (cada uma exatamente `1`) nos dois controles de instalação; ambas ficam desdefinidas por padrão, então as instalações permanecem desativadas até um mantenedor optar por elas após testar essa plataforma. Sem isso, recursos/somas de verificação podem ser publicados sem um feed assinado do atualizador. Com isso, a publicação do feed exige chave/senha de assinatura protegidas, manifesto exato e bytes de pacote assinados, recursos publicados verificados e promoção autenticada. As assinaturas do atualizador são distintas da assinatura de instaladores do SO e das chaves de publicadores de plugins.

Os testes padrão do atualizador omitem a aceitação real de AppImage. Os dois testes ignorados exigem uma fixture AppImage real e descartável que informe a versão 4.0.0 (a asserção atual da fixture), FUSE e o signer do cargo-packager; a substituição também exige uma tela. Defina `TIKTOOLS_TEST_APPIMAGE`, liste os testes e execute deliberadamente `preflight_runs_a_real_appimage` e `packager_replaces_a_running_disposable_appimage_without_touching_its_profile` com `-- --ignored --nocapture`. Não substitua por uma árvore extraída: a detecção de montagem difere. Observe separadamente a substituição, a versão, o reinício e o perfil preservado. O NSIS precisa de sua própria aceitação pós-saída; o processo antigo não pode certificar o sucesso do instalador.

```sh
bun scripts/task.ts widgets
bun scripts/task.ts frontend-build
bun scripts/task.ts rust build -p tiktools-desktop --release --locked
RELEASE_TAG=v4.2.2 RELEASE_PLATFORM=linux-x86_64 bun scripts/task.ts package
```

```powershell
$env:RELEASE_TAG = 'v4.2.2'
$env:RELEASE_PLATFORM = 'windows-x86_64'
bun scripts/task.ts package
```

```sh
TIKTOOLS_TEST_APPIMAGE=/absolute/path/disposable-v4.0.0.AppImage bun scripts/task.ts rust test -p tiktools-app-update --locked preflight_runs_a_real_appimage -- --ignored --nocapture
```
