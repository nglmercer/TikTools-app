---
title: "Contrats et découverte de l’API de contrôle"
docId: "developer.control-api"
translationKey: "developer.control-api"
locale: fr
audience: "developer"
featureStatus: "available"
contentStatus: "reviewed"
sourceLocale: "en"
sourceRevision: "24f97a3a21a51760d441a4706863b92883be0bfb450e8410f21c1959cc3c2602"
translationRevision: "30387ad3e4316b0e7a4e18a08ed917dba44ba9b0ef816eb691d04d3b11950ff3"
order: 70
---

# Contrats et découverte de l’API de contrôle {#control-api-contracts-and-discovery}

## Objectif et prérequis {#goal-and-prerequisites}

Appeler le contrat publié par l’hôte sans inventer de noms de méthodes ou schémas de réponse. Utilisez un hôte privé actif et la CLI correspondante. Le [registre Rust](https://github.com/RemakeLive/TikTools-app/blob/remake/crates/tiktools-control-api/src/registry.rs) canonique décrit les méthodes ; les modules d’enregistrement fournissent leurs schémas, capacités, exigences de bureau et indicateurs de concurrence. Découvrez la compilation réelle avant de choisir une opération.

## Examiner, puis appeler {#inspect-then-call}

```sh
target/debug/tiktools api discover
target/debug/tiktools api schema system.info
target/debug/tiktools api call system.info '{}' --format json
target/debug/tiktools api verify --sandbox
```

La dernière commande utilise un environnement de vérification isolé. Elle ne valide pas une connexion LIVE réelle. Pour stdio/IPC local, le protocole utilise du JSON délimité par lignes ; WSS distant transporte un message par trame et exige d’abord `collaboration.hello`.

```json
{"jsonrpc":"2.0","id":"info-1","method":"system.info","params":{}}
```

Une réponse reprend l’identifiant et contient `result` ou `error`. Les erreurs utilisent une chaîne `code`, un message et des `data` sûres facultatives ; ne supposez pas les codes d’erreur numériques d’un autre serveur JSON-RPC. Les notifications utilisent `method:"event"` et `params:{topic,data}`. Séparez les notifications de la résolution des réponses en attente.

## Préserver les métadonnées {#preserve-metadata}

Les appels versionnés peuvent porter `meta.expectedRevision` au niveau supérieur. Les appels durables lient aussi un identifiant de commande et une instance d’hôte selon la découverte. Lisez `meta.resourceVersions`, `meta.command` et `meta.hostInstanceId` avec le résultat métier. Les révisions sont des chaînes décimales, pas des nombres JavaScript. L’utilitaire `callWithMeta` de l’interface dans `src/web/shared/api/control-contracts.ts` préserve cette enveloppe.

## Résultat attendu et état {#expected-result-and-status}

Une méthode découverte est prise en charge par cette compilation d’hôte ; les permissions distantes et restrictions de ressources s’appliquent toujours. Les méthodes de propriétaire local ne sont pas implicitement des méthodes distantes. Les requêtes génériques conservent le même parcours d’opération que les enveloppes SDK typées. Les références techniques partagées doivent dériver du registre/des schémas plutôt que d’un second tableau de méthodes maintenu manuellement.

## Récupération {#recovery}

Pour `method_not_found`, comparez la découverte et les versions client/hôte. Pour `revision_conflict`, conservez la proposition et comparez les versions actuelles. Un délai de transport dépassé peut laisser une mutation acceptée en cours ; interrogez son identifiant de commande original conservé lorsque cela est pris en charge. Ne créez jamais un nouvel identifiant simplement pour contourner l’incertitude. Poursuivez avec les [agents](agents.md) ou la [récupération distante](remote-client.md).

## Référence versionnée des méthodes {#method-reference}

Générée depuis l’instantané de découverte versionné dans le dépôt ; l’hôte actif reste l’autorité.

<!--@include: ../../../.generated/control-api.fr.md-->

## Détails de fonctionnement {#operational-details}

Utilisez un `TIKTOOLS_HOME` jetable, retirez les variables héritées selon [stockage](storage.md), démarrez `tiktools host --ipc` et utilisez la même racine dans le terminal de contrôle. La recette suppose le workflow jetable `docs-example` ; créez d’abord l’exemple désactivé d’[automatisation](automations.md#operational-details). Conservez révision de `meta.resourceVersions` et `meta.hostInstanceId` de la lecture ; remplacez `REVISION`/`HOST_INSTANCE`. Gardez un ID stable avec sa charge exacte. Après timeout, consultez l’ID original puis actualisez la ressource ; `accepted`, `running`, `unknown` n’autorisent pas un nouvel effet. Un conflit impose une nouvelle lecture/revue, pas un écrasement automatique. `points.adjust` est additif : ID de commande admis, sans révision attendue.

`--include-meta` conserve résultat et métadonnées ; la sortie ordinaire extrait le résultat. `--dry-run --explain` valide/planifie sans exécuter ; explications sur stderr, JSON sur stdout. Les appels destructifs exigent `--confirm`. La sortie masque les secrets reconnus ; `--secrets-visible` change seulement le rendu CLI et ne retrouve pas les valeurs cachées par l’hôte. Relisez manuellement. `api events` limite durée/nombre et filtre les sujets. `api event get <name>` recherche dans le journal de flux borné via `ui.feed.backfill` (aucun nouveau RPC), avec `--type`, `--author` et `--limit` ; le nom correspond à n'importe quel champ de texte, sans tenir compte de la casse. Discovery reste l’autorité sur features/permissions ; les descriptions générées gardent le texte exact du registre.

```sh
tiktools api discover --json
tiktools api schema workflows.disable --json
tiktools api call workflows.get '{"id":"docs-example"}' --include-meta --json
tiktools api call workflows.disable '{"id":"docs-example"}' --expected-revision REVISION --command-id docs-disable-001 --host-instance-id HOST_INSTANCE --include-meta --dry-run --explain --json
tiktools api call workflows.disable '{"id":"docs-example"}' --expected-revision REVISION --command-id docs-disable-001 --host-instance-id HOST_INSTANCE --include-meta --json
tiktools api call collaboration.commands.get '{"commandId":"docs-disable-001"}' --json
tiktools api call points.adjust '{"uniqueId":"docs-viewer","delta":1}' --command-id docs-points-001 --host-instance-id HOST_INSTANCE --include-meta --dry-run --json
tiktools api events --topics live.status --timeout 5 --max-events 2
tiktools api event get rose --type gift --author mango --limit 10 --json
```

```json
{"jsonrpc":"2.0","id":1,"method":"workflows.disable","params":{"id":"docs-example"},"meta":{"expectedRevision":"1","commandId":"docs-disable-001","hostInstanceId":"HOST_INSTANCE"}}
```

```json
{"jsonrpc":"2.0","id":1,"result":{"id":"docs-example","enabled":false},"meta":{"hostInstanceId":"HOST_INSTANCE","resourceVersions":[{"kind":"workflow","id":"docs-example","scope":"host","revision":"2"}],"command":{"commandId":"docs-disable-001","state":"succeeded"}}}
```

```json
{"jsonrpc":"2.0","id":1,"error":{"code":"revision_conflict","message":"Resource revision changed","data":{"resourceVersions":[{"kind":"workflow","id":"docs-example","scope":"host","revision":"2"}]}}}
```

## Opérations en ligne de commande {#command-line-operations}

Chaque opération de ce guide est aussi disponible depuis la CLI — hors ligne, scriptable et adaptée aux agents. Les lignes d'usage sont la syntaxe du parseur et restent en anglais dans toutes les langues.

<!--@include: ../../../.generated/cli-domain-host.fr.md-->

Consultez la [référence complète des commandes](cli.md) pour les conventions, la sortie JSON et les marqueurs d’opérations destructives.
