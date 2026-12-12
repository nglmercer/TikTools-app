---
title: "Clients distants et récupération"
docId: "developer.remote-client"
translationKey: "developer.remote-client"
locale: fr
audience: "developer"
featureStatus: "experimental"
contentStatus: "reviewed"
sourceLocale: "en"
sourceRevision: "e92e3a6aaa7ab8aaf82a2bcc35ecd6ac7707dc504cd69db6f5ba814650247576"
translationRevision: "a61d5ba01c900d32461eb1aa2c089e2430006b17f385a215383d4d5f10aa6a16"
order: 90
---

# Clients distants et récupération {#remote-clients-and-recovery}

## Objectif et prérequis {#goal-and-prerequisites}

Pilotez un hôte depuis un autre appareil sans créer de cœur LIVE local. Le contrôle à distance n’est compilé ni dans l’hôte ni dans la CLI : c’est le plugin installable `tiktools.remote-control`, qui possède son relais WSS et n’atteint l’hôte que par le canal `host.call`, limité par capacités. Il vous faut une connexion Cloud sur l’hôte, le plugin installé et activé, et une invitation d’équipe approuvée par le propriétaire (voir [collaboration](collaboration.md) pour les droits et [transports](transports.md) pour les autres routes).

Les commandes `tiktools remote inspect|pair`, les options `--remote-profile` et `--fingerprint`, les fichiers de profil, la fonctionnalité SDK `remote-profiles` et l’assistant `RecoveryStream` n’existent plus. `tiktools-desktop --controller` et `--remote-profile` sont refusés au démarrage, avec un message qui renvoie au plugin.

## Démarrer la passerelle du plugin {#start-the-plugin-gateway}

L’implémentation de référence est [`examples/plugin-remote`](https://github.com/RemakeLive/TikTools-app/tree/remake/examples/plugin-remote). C’est un exemple, non un plugin empaqueté : le paquet de production est construit depuis le dépôt externe des plugins. Son manifeste fournit quatre actions, que la CLI peut exécuter une fois le plugin installé et démarré :

```sh
tiktools plugin start tiktools.remote-control
tiktools plugin action tiktools.remote-control.test --live
tiktools plugin tiktools.remote-control start --params '{"hostId":"HOST_ID","deviceId":"DEVICE_ID"}'
tiktools plugin action tiktools.remote-control.status
tiktools plugin tiktools.remote-control stop
```

`test` vérifie le canal vers l’hôte, `start` ouvre le relais pour un hôte et un appareil appairés, `stop` le ferme et `status` indique `running` ou `stopped`. Les mêmes actions sont des boutons de la page **Remote Control** du plugin. Remplacez `HOST_ID` et `DEVICE_ID` par les identifiants affichés après l’enrôlement de l’hôte et du contrôleur.

## Comment l’exemple s’authentifie {#how-the-example-authenticates}

Le plugin ne reçoit jamais de jeton porteur, de poignée `ControlApi`, de cookies ni de paramètres bruts. Il demande deux choses à l’hôte via `host.call` :

1. `cloud.status` renvoie l’origine du Cloud, qui n’est pas secrète.
2. `remote.controller.ticket` renvoie un ticket de relais de courte durée, à usage unique, que l’hôte émet avec sa propre session Cloud.

Avec cela, il ouvre `/api/v3/remote/socket`, envoie le ticket, attend une trame `ready` avec le rôle `controller`, puis transmet chaque trame `command` admise à `remote.command.dispatch`. L’hôte maîtrise l’expiration, la révision de politique et l’identité : un plugin ne peut donc pas falsifier l’autorisation d’un contrôleur. Seule une liste fermée d’opérations de lecture est exécutée (état LIVE, lectures de workflows, d’automatisations et de compétitions, informations et classement des points) ; toute autre est refusée. L’appairage et les droits se gèrent avec `remote.pair.list`, `remote.grant.list` et `remote.grant.revoke`. Une connexion au relais ne prouve que le transport, jamais l’autorité RPC.

## Préserver l’identité des commandes {#preserve-command-identity}

Lisez une ressource avec ses métadonnées avant une mutation prise en charge. Conservez sa révision de base, l’instance d’hôte et l’identifiant de commande durable. Si la connexion disparaît après soumission, interrogez `collaboration.commands.get` avec cet identifiant original. Un reçu est historique ; actualisez séparément la ressource. La désactivation/suppression de workflows, les ajustements de points et les brouillons d’automatisation désactivés appartenant à l’auteur ont des contrats et autorisations différents.

## Résultat attendu et état {#expected-result-and-status}

Le contrôle à distance est expérimental. Démarrer le relais, terminer l’appairage ou disposer d’une liaison prête n’autorise pas des modifications arbitraires : le plugin reçoit une session neuve, étroite et limitée dans le temps à chaque appel. Les lectures distantes d’automatisations exposent des résumés fermés, jamais une source modifiable ; l’activation/le déclenchement à distance et l’adoption par le propriétaire local restent distincts. Le bureau n’a, dans cette version, ni fenêtre de contrôleur ni journal lié à un profil.

## Récupérer {#recover}

En cas de rupture de séquence, utilisez le chemin négocié d’instantané/reprise de l’abonnement et effacez les projections privées si l’identité change. Ne rejouez pas automatiquement les mutations métier après une reconnexion. Si le socket du relais se ferme, le plugin consigne la raison et conserve son runtime jusqu’à ce que vous exécutiez `stop` ; exécutez `stop` puis `start` de nouveau, ce qui demande un nouveau ticket. La validation réelle sur plusieurs PC doit être rapportée séparément des tests en boucle locale.

## Détails de fonctionnement {#operational-details}

Appliquez chaque événement fiable à l’instantané/projection correspondant avant `acknowledge` ; confirmer avant perd la preuve de récupération. Reprenez seulement avec les mêmes instance, abonnement, session et permissions. Lacune, contexte changé, curseur refusé ou fermeture du navigateur après gap imposent de nouveaux instantanés autorisés puis un abonnement. Ne rejouez pas de mutations depuis l’historique. Utilisez la [recette métadonnées/ID original](control-api.md#operational-details) pour les écritures incertaines.

L’`event` local contient `{topic,data?}` ; une variante unitaire peut omettre les données. À distance, `event.params` est ReliableEvent avec séquence textuelle, ID, version de ressource et acteur. `event.gap` est une méthode distincte. Ces enveloppes sont illustratives, sans replay durable des effets perdus.

```json
{"jsonrpc":"2.0","method":"event","params":{"topic":"live.status","data":{}}}
{"jsonrpc":"2.0","method":"event","params":{"topic":"workflow.changed","data":{},"hostInstanceId":"h1","subscriptionId":"s1","sequence":"7","eventId":"e7","resource":{"kind":"workflow","id":"docs-example","scope":"host","revision":"2"},"actor":{"principalId":"owner"}}}
{"jsonrpc":"2.0","method":"event.gap","params":{"lost":3,"resync":true}}
```

## Opérations en ligne de commande {#command-line-operations}

Chaque opération de ce guide est aussi disponible depuis la CLI — hors ligne, scriptable et adaptée aux agents. Les lignes d'usage sont la syntaxe du parseur et restent en anglais dans toutes les langues.

<!--@include: ../../../.generated/cli-domain-web.fr.md-->

Consultez la [référence complète des commandes](cli.md) pour les conventions, la sortie JSON et les marqueurs d’opérations destructives.
