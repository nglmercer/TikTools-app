---
title: "Présentation du développement de plugins"
docId: "developer.plugins.index"
translationKey: "developer.plugins.index"
locale: fr
audience: "developer"
featureStatus: "available"
contentStatus: "reviewed"
sourceLocale: "en"
sourceRevision: "5ed65f856ca0a7899fb1cf2bac91489608bc6236b17b27b62bd6258c9ff90c3a"
translationRevision: "6e9f74998d5f8dff958d9ee20a84de6df2bbf35ffff1a0b7057a6b99c44ab672"
order: 240
---

# Présentation du développement de plugins {#plugin-development-overview}

## Objectif et prérequis {#goal-and-prerequisites}

Choisir la plus petite frontière de plugin répondant à votre intégration. TikTools découvre les paquets d’exécution depuis les racines intégrées, utilisateur et de développement ; ajouter un paquet ne nécessite pas de recompiler un plugin nommé dans l’hôte. Utilisez le kit de développement/SDK correspondant et un profil privé de développement avant de tester des effets.

## Suivre le parcours de création {#follow-the-authoring-path}

1. Commencez par le [démarrage rapide](quickstart.md) pour générer, valider et compiler un paquet isolé.
2. Choisissez un [environnement d’exécution](runtimes.md) selon les dépendances natives et la confiance, pas seulement l’extension du fichier.
3. Déclarez les [permissions et l’interface](permissions-ui.md) pour que l’hôte puisse examiner les effets et afficher la configuration.
4. Consultez l’[empaquetage et le registre](packaging-registry.md) pour l’intégrité, la confiance de l’éditeur et la politique de mise à jour.

L’autorité Rust de bas niveau est [`tiktools-plugin-api`](https://github.com/RemakeLive/tiktools-plugin-sdk/tree/88363b3eaad85ac45036e93b1074e9748df134b7/crates/tiktools-plugin-api) : validation du manifeste, protocole et contrats d’interface. [`tiktools-plugin-sdk`](https://github.com/RemakeLive/tiktools-plugin-sdk/tree/88363b3eaad85ac45036e93b1074e9748df134b7/crates/tiktools-plugin-sdk) fournit l’interface de création Rust ; `@tiktools/plugin-sdk` contient les utilitaires TypeScript et le [schéma pour l’éditeur](https://github.com/RemakeLive/tiktools-plugin-sdk/blob/f1ef687d26c1a41433be45c270fcdcf1f3952471/packages/plugin-sdk/plugin.schema.json). Le chargement à l’exécution appartient à `crates/tiktools-plugin-loader`, pas à l’interface.

## Comprendre les contributions {#understand-contributions}

Une action demande un effet via un résultat typé. Les sources d’événements publient des déclencheurs ; les observateurs reçoivent des enveloppes métier stables `{topic,data}` avec livraison bornée. Les processeurs ajoutent des éléments sans effet sous `event.intel`, avec échéances, fusion déterministe et isolation des défaillances. Les paramètres/actions déclaratifs permettent à l’hôte d’afficher une configuration ordinaire. Une page compilée personnalisée utilise un courtier de plugin restreint dans son propre cadre/fenêtre ; son script ne fait jamais partie du runtime Vue principal.

Les modèles du manifeste contribuent des documents de règles prêts à l’emploi, et non des effets exécutables. L’hôte les valide et les place dans un espace de noms, puis les expose dans la galerie de modèles d’automatisation uniquement tant que le plugin est installé, activé et disponible ; la désactivation ou la désinstallation les retire du snapshot suivant. Utilisez le même contrat de texte localisé pour les titres, descriptions et textes de paramètres des modèles afin que le contenu de la galerie suive la langue de l’interface.

```sh
bun scripts/task.ts test bun packages
bun scripts/task.ts rust test -p tiktools-plugin-api --locked
```

Ce sont des vérifications ciblées hôte/SDK, pas la validation d’un paquet externe arbitraire.

## Résultat attendu et état {#expected-result-and-status}

Les parcours natif, processus, déclaratif et `napi-vm` fondé sur QuickJS sont implémentés. WASM est un emplacement d’exécution facultatif sans moteur général actif dans les compilations normales. Les intégrations d’exemple se trouvent dans le [dépôt distinct plugins-example-tiktools](https://github.com/nglmercer/plugins-example-tiktools) ; les noms de sources dans les anciens documents n’en font pas des fonctions produit embarquées.

## Récupération {#recovery}

En cas d’échec de découverte, examinez la compatibilité du manifeste, la priorité des racines, la cible et le chemin d’entrée. Pour une intention refusée, examinez les capacités déclarées et accordées au lieu de contourner l’hôte. Un démarrage incertain doit être résolu avant remplacement. Les frontières natives/processus conservent les limites de confiance du système ; le nom de l’environnement ne prouve jamais l’existence d’un bac à sable.
