---
title: "Installer et gérer les plugins"
docId: "user.plugins.index"
translationKey: "user.plugins.index"
locale: fr
audience: "user"
featureStatus: "available"
contentStatus: "reviewed"
sourceLocale: "en"
sourceRevision: "246a3f2c83ff7f630106422ad5d597148417ea3a4e930a1dbefa9b96d1591fea"
translationRevision: "b5f36a879d8043d663b6f528d7f8d1e740bbe42d17034b45bf58691629cd0d04"
order: 10
---

# Installer et gérer les plugins {#install-and-manage-plugins}

## Objectif et prérequis {#goal-and-prerequisites}

Ajouter une intégration, examiner les accès demandés et confirmer que ses actions sont utilisables. Il faut un paquet de bureau compatible avec le système d’exploitation, l’architecture et la version d’hôte du plugin. Les opérations de catalogue distant et de téléchargement nécessitent un accès réseau ; certains services liés au compte nécessitent aussi une [connexion Cloud](../cloud/account.md).

## Examiner avant d’activer {#review-before-enabling}

1. Ouvrez **Plugins** et examinez Installed, Explore ou Updates. Explore demande uniquement des entrées de plugins. Les modèles et profils d’automatisation se trouvent dans [Automations](../automations/templates.md).
2. Sélectionnez un plugin pour examiner sa description, sa version, sa compatibilité et son environnement d’exécution. Vérifiez l’éditeur et les capacités ou permissions demandées plutôt que de vous fier uniquement à un nom familier.
3. Utilisez le parcours d’installation pour examiner l’aperçu du paquet. Examinez la version exacte, les informations de signature, les accès demandés et les différences avec une version installée avant de confirmer l’installation.
4. Attendez le résultat de la tâche de paquet. Téléchargement, installation et activation sont des étapes distinctes ; une fiche de catalogue seule ne signifie pas que l’environnement d’exécution est prêt.
5. Ouvrez le volet Settings ou Connection du plugin. Fournissez l’adresse de son service et ses identifiants uniquement dans les champs prévus. Utilisez la vérification de connexion déclarée lorsqu’elle est proposée.
6. Activez le plugin, puis vérifiez l’apparition de ses types d’action ou pages. Créez une [règle de journalisation](../automations/first-rule.md) ciblée avant d’attacher une action externe puissante.

Les plugins peuvent exécuter du code natif ou des processus séparés. Une frontière de processus peut isoler un plantage, mais ne constitue pas un bac à sable du système d’exploitation. Installez des logiciels provenant d’éditeurs de confiance. Une signature valide identifie la provenance vérifiée d’un paquet ; elle ne rend pas chaque effet approprié à votre usage.

## Choisir comment les plugins se mettent à jour {#choose-how-plugins-update}

Le comportement des mises à jour a deux niveaux. Pour tous les plugins, ouvrez **Plugins**, puis le menu d’outils du catalogue, puis **Préférences** :

- **Canal** sélectionne les versions **Stable** ou **Bêta**.
- **Mises à jour automatiques** est l’une de ces options : **Ne jamais vérifier**, **Me prévenir**, **Installer les correctifs automatiquement** ou **Installer les correctifs et les nouveautés automatiquement**.
- **Vérifier toutes les** fixe l’intervalle, de 1 à 168 heures.
- **Autoriser l’installation de paquets locaux** permet d’installer un fichier `.plugin` depuis le disque.

Pour remplacer les valeurs par défaut d’un plugin installé depuis un registre, ouvrez ses détails, allez dans **Versions** et modifiez son propre canal et son réglage de mise à jour automatique, ou choisissez **Conserver cette version (épingler)** pour qu’il n’évolue plus. Les mêmes commandes existent sous la forme `tiktools plugin policy`, `plugin pin` et `plugin unpin`. Une mise à jour qui demande de nouvelles autorisations ou une nouvelle version majeure attend toujours votre examen, quel que soit le réglage.

## Connexions aux serveurs et webhooks Cloud {#server-connections-and-cloud-webhooks}

Les plugins qui parlent à un service externe conservent l’adresse et les identifiants de ce service dans le panneau **Connexions aux serveurs** de **Connections**. Sélectionnez un serveur pour modifier ses paramètres et lancer son test de connexion.

Quand l’hôte annonce les intégrations Cloud, une zone **Webhooks** apparaît à côté de **Serveurs**. Elle permet à un service externe d’envoyer des événements à votre compte :

1. Saisissez un nom de connexion de 1 à 120 caractères et choisissez **Créer le webhook**.
2. Copiez maintenant l’adresse de livraison et le secret de signature. Le secret n’est affiché qu’une fois : utilisez **Copier le secret**, conservez-le là où le service externe garde ses secrets de signature, puis choisissez **Terminé**.
3. Chaque connexion indique si elle est **Active** ou **Révoquée**. **Événements** liste les livraisons récentes reçues, et **Déconnecter** (suivi de **Confirmer la déconnexion**) la révoque.

Les webhooks nécessitent une [connexion Cloud](../cloud/account.md) et sont distincts des paramètres de serveur des plugins et de votre connexion TikTok.

## Plugins que vous pouvez rencontrer {#plugins-you-may-find}

Ces plugins facultatifs sont publiés dans le dépôt de plugins séparé. Ce que Explore propose réellement dépend du registre utilisé : vérifiez d’abord la version et les accès demandés.

| Plugin | Ce qu’il fait | Notes de configuration |
| --- | --- | --- |
| Hotkeys (`hotkeys`) | Publie des événements de raccourcis globaux et de séquences de touches (`hotkey.pressed`) que les automatisations peuvent utiliser comme déclencheur, et signale l’état de l’écouteur sous la forme `hotkey.status`. | Bureau uniquement. Il utilise une extension native : examinez son niveau de confiance avant de l’activer. |
| Minecraft Server (`minecraft.server`) | Pilote un serveur Minecraft local via le mod CommandAPI : donner des objets, faire apparaître des mobs, appliquer des effets, changer la météo, envoyer des messages et exécuter des commandes. | Renseignez la **Server URL** ; son port change à chaque démarrage de Minecraft, sauf si vous le fixez en jeu. Il n’y a pas de sonde de connexion : utilisez un test d’action. |
| PEAK Game (`peak.game`) | Pilote PEAK via son PEAKapi local : fait apparaître des objets, des entités et des dangers, et supprime ce que l’API a créé. | Démarrez PEAK une fois avec BepInEx et PEAKapi, puis utilisez **Connect automatically** sur sa page de connexion pour importer le jeton. |
| R.E.P.O. Game (`repo.game`) | Pilote R.E.P.O. via son API REST locale : fait apparaître des ennemis, des objets, des objets de valeur et des améliorations, soigne ou ressuscite un joueur et supprime les ennemis créés par l’API. | Démarrez R.E.P.O. une fois avec REPOapi, puis utilisez **Connect automatically** sur sa page de connexion. |
| Sonora (`sonora`) | Pilote un lecteur Sonora en cours d’exécution : rechercher et lire, rechercher et mettre en file, lire, mettre en pause, piste suivante et précédente. | Laissez le chemin du socket vide pour utiliser le socket de contrôle par défaut du lecteur. |
| Text Intelligence (`textintel`) | Processeur de pré-filtrage qui analyse les commentaires du chat et les noms des spectateurs avec un moteur local avant l’exécution des filtres d’automatisation. Les annotations apparaissent sous `event.intel` et les champs bruts ne sont jamais modifiés. | Choisissez ce qu’il analyse dans ses paramètres. Si l’analyse échoue, l’événement d’origine passe sans modification. |

## Résultat attendu et état {#expected-result-and-status}

L’examen des paquets, les tâches d’installation, les préférences de plugins et la gestion des versions sont disponibles. Les actions réelles dépendent du manifeste installé, des capacités de l’hôte et du service externe. Les processeurs d’événements ont leur propre panneau et peuvent ajouter des champs d’analyse facultatifs aux événements ; les champs bruts restent distincts.

## Récupération {#recovery}

En cas d’échec d’installation, lisez l’erreur de tâche pour identifier un problème de compatibilité, signature, exécution ou téléchargement. N’affaiblissez pas la vérification simplement pour effacer l’erreur. Si une mise à jour pose problème, examinez les versions conservées et utilisez le retour arrière lorsqu’il est disponible. Examinez les automatisations dépendantes avant de désactiver ou désinstaller un plugin. Gardez des [sauvegardes](../preferences/backups.md) des données et configurations des plugins avant de les supprimer.

<TourFrame id="plugin" locale="fr" title="Démo : plugins" />

## Opérations en ligne de commande {#command-line-operations}

Chaque opération de ce guide est aussi disponible depuis la CLI — hors ligne, scriptable et adaptée aux agents. Les lignes d'usage sont la syntaxe du parseur et restent en anglais dans toutes les langues.

<!--@include: ../../../../.generated/cli-domain-plugin.fr.md-->

<!--@include: ../../../../.generated/cli-domain-registry.fr.md-->

<!--@include: ../../../../.generated/cli-domain-processor.fr.md-->

Consultez la [référence complète des commandes](../../developer/cli.md) pour les conventions, la sortie JSON et les marqueurs d’opérations destructives.

<TourFrame id="pluginSetup" locale="fr" title="Guide interactif : Configurer un plugin" />
