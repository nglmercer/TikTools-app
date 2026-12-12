---
title: "Documentation TikTools"
docId: site.home
translationKey: site.home
locale: fr
audience: all
featureStatus: available
contentStatus: reviewed
sourceLocale: en
sourceRevision: "e68608134d753e87bdf767be6642ed7fe2ded8e3c5b26d70f2be86e2f8ecba7b"
translationRevision: "3fde69dfb34bc4bec3d5c9c565283c92aff0e9d177a3019f1d0279fe83190d09"
layout: page
order: 0
---

<DocsHome>

<template #eyebrow>

TikTools / Outils pour vos LIVE

</template>


<template #intro>

# Votre LIVE.<br />Vos règles. {#tiktools-documentation}

Connectez TikTok LIVE, automatisez les réponses et créez des incrustations OBS. Essayez l’interface réelle avec des données fictives.

</template>

<template #actions="{ demoHref }">

<a :href="demoHref" target="_self">Essayer TikTools</a>
[Télécharger TikTools](https://github.com/RemakeLive/TikTools-app/releases)

</template>

<template #start>

## Passez à votre prochain LIVE {#start-here}

Prêt à diffuser ? Installez TikTools pour Windows ou Linux, connectez un créateur et découvrez les premiers événements de votre audience.

1. [**Vérifier les prérequis** <span>Trouvez la configuration adaptée à votre système.</span>](./user/requirements.md)
2. [**Installer TikTools** <span>Téléchargez et ouvrez un binaire publié.</span>](./user/installation.md)
3. [**Se connecter à un LIVE** <span>Consultez vos premiers événements dans le flux en direct.</span>](./user/first-live.md)

</template>

<template #directory>

## Créez une configuration à votre image {#explore-the-guides}

Faites fonctionner votre installation ou enrichissez-la avec vos propres plugins.

</template>

<template #user>

### [Guides d’utilisation](./user/index.md) {#user-guides}

Connectez votre diffusion, récompensez vos spectateurs et automatisez les moments qui comptent. Suivez chaque parcours du premier clic jusqu’à un résultat que vous pouvez vérifier.

- [Créer votre première automatisation](./user/automations/first-rule.md)
- [Configurer OBS et les incrustations](./user/overlays/index.md)
- [Comprendre les points des spectateurs](./user/points/rules.md)

</template>

<template #developer>

### [Guides de développement](./developer/index.md) {#developer-guides}

Travaillez avec l’hôte Rust, l’interface Vue et l’API de contrôle typée. Commencez ici si vous développez ou étendez l’application.

- [Préparer votre environnement de développement](./developer/setup.md)
- [Explorer l’architecture et les contrats](./developer/architecture.md)
- [Créer votre premier plugin](./developer/plugins/quickstart.md)

</template>

<template #resources>

## Tout pour continuer {#resources}

- [**Référence des composants d’interface** <span>17 familles avec exemples interactifs, états et code source.</span>](./developer/components/index.md)
- [**Dépannage** <span>Consultez les diagnostics et résolvez les problèmes courants.</span>](./user/preferences/troubleshooting.md)
- [**Notes de version** <span>Consultez les changements avant la mise à jour.</span>](./releases/index.md)

</template>

<template #footer>

La démo dans le navigateur utilise la véritable interface TikTools avec des données fictives. Aucune installation ni aucun compte ne sont nécessaires pour l’essayer. Les guides couvrent les prérequis de votre installation réelle.

[Code source sur GitHub](https://github.com/RemakeLive/TikTools-app)

</template>

</DocsHome>
