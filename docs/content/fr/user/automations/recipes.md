---
title: "Adapter des recettes pratiques d’automatisation"
docId: "user.automations.recipes"
translationKey: "user.automations.recipes"
locale: fr
audience: "user"
featureStatus: "available"
contentStatus: "reviewed"
sourceLocale: "en"
sourceRevision: "603d47b301028342848c54ec4dabc7b37ba1e25d111addca711ff55d9258f045"
translationRevision: "38fc22e33ca2fe74d35d14379eea7a236581da94801181146753b55506f7c94c"
order: 30
---

# Adapter des recettes pratiques d’automatisation {#adapt-practical-automation-recipes}

## Objectif et prérequis {#goal-and-prerequisites}

Transformer une [règle de journalisation](first-rule.md) fonctionnelle en réactions précisément ciblées. Il faut un profil actif et des champs d’événement observés. Commencez avec des actions `core.log` ; remplacez-les par un autre effet seulement après avoir confirmé la correspondance et la fréquence.

## Reconnaître une commande de chat {#match-a-chat-command}

Le hôte analyse les commandes de style bot pour vous. Quand un commentaire commence par l'un de `!` `/` `-` `.` `$` `>` `?` immédiatement suivi d'un mot, l'événement `live.chat` porte trois champs supplémentaires : `event.data.command` (le mot sans le préfixe, en minuscules), `event.data.args` (tout ce qui suit le mot, sans espaces superflus) et `event.data.prefix` (le caractère utilisé par le spectateur). Le chat ordinaire ne porte aucun d'eux, et le hôte les dérive du commentaire lui-même : une règle ne nettoie jamais les préfixes ni ne compare la casse à la main. Le sélecteur liste la famille générique `live.*` : ces règles reçoivent déjà chaque événement TikTok de leur type, tandis que les déclencheurs `tiktok.*` spécifiques et les règles enregistrées avec eux continuent de fonctionner telles quelles.

Créez un événement `live.chat` avec `event.data.command` égal (`eq`) à `hello` — sans préfixe, en minuscules. Journalisez :

```text
Bonjour {{ event.user.uniqueId }}
```

Les spectateurs peuvent taper `!hello`, `/hello` ou `-hello` avec n'importe quelle capitalisation ; la règle les accepte tous car le mot de commande est le vrai critère. Utilisez un délai par utilisateur de `30` secondes : cela limite la répétition d'un spectateur tout en laissant à un autre sa propre opportunité.

Pour une commande avec arguments, ajoutez une seconde condition `event.data.args` différent (`neq`) d'une valeur vide, afin que la commande seule sans arguments ne se déclenche pas. Lisez les arguments dans les modèles d'action avec <code v-pre>{{ event.data.args }}</code> — une règle de demande de chanson les transmet directement à son action de recherche, sans aucune configuration de suppression de préfixe. Les anciennes règles qui filtrent `event.data.comment` avec starts-with continuent de fonctionner telles quelles.

Les réactions réservées aux modérateurs ou aux abonnés utilisent la même règle de champ : ajoutez `event.user.isModerator` ou `event.user.isSubscriber` avec `is-true`. L’un ou l’autre champ peut être `null` ou absent lorsque la plateforme ne signale pas ce rôle ; n’utilisez donc pas `is-false` comme condition fiable de « non modérateur » ou « non abonné », sauf si les événements inspectés portent explicitement `false`.

## Choisir un opérateur de comparaison {#choose-a-comparison-operator}

Chaque opérateur compare la valeur de l'événement à son chemin avec une valeur ou une liste de valeurs.

| Opérateur | Comparaison | Lettres |
| --- | --- | --- |
| `eq` | Égalité exacte ; numérique quand les deux côtés sont des nombres | Sensible à la casse |
| `neq` | Égalité inversée ; avec une liste, « n'est aucun de » | Sensible à la casse |
| `in` | La valeur entière égale une entrée de la liste, espaces ignorés | Insensible à la casse |
| `contains` | Sous-chaîne n'importe où dans la valeur | Insensible à la casse |
| `starts-with` | Préfixe de la valeur | Insensible à la casse |
| `not-starts-with` | Préfixe absent ; avec une liste, chaque préfixe doit être absent | Insensible à la casse |
| `gt` `gte` `lt` `lte` | Comparaison numérique ; ne correspond jamais au texte brut | — |
| `is-true` `is-false` | État booléen, sans valeur comparée | — |

L'astuce du texte vide de la recette de commande dépend de ce tableau : `neq` contre une valeur vide ne passe que lorsque le champ contient du texte réel, car un champ absent ou vide compare égal à celle-ci.

## Enregistrer un cadeau répondant au critère {#record-a-qualifying-gift}

Créez un événement `tiktok.gift` avec `event.data.diamondCount` supérieur ou égal (`gte`) à `10`. Journalisez :

```text
Cadeau {{ event.data.giftName }} de {{ event.user.uniqueId }}
```

Examinez d’abord les détails des cadeaux réels. La valeur en diamants, le nombre de répétitions et l’indicateur de fin d’un cadeau sont des champs différents. Si vous souhaitez réagir uniquement à la fin, vérifiez que la charge utile entrante fournit `event.data.repeatEnd`, puis utilisez la condition booléenne vraie. Un filtre sur le nom seul ne garantit pas une exécution par série terminée.

## Limiter une réaction partagée {#bound-a-shared-reaction}

Créez un événement `tiktok.follow` avec un délai global de `10` secondes. Reliez une courte action de journalisation. Si deux spectateurs s’abonnent dans cet intervalle, le délai global peut supprimer la réaction suivante. Utilisez plutôt une portée par utilisateur lorsque chacun doit disposer de sa propre autorisation.

Pour plusieurs actions, ordonnez la liste et conservez le mode exécutant toutes les actions lorsque chaque étape est nécessaire. Le mode aléatoire choisit une action ; il n’exécute pas toutes les étapes dans un ordre aléatoire. Ajoutez `core.delay` uniquement lorsque les étapes suivantes doivent attendre.

## Résultat attendu et état {#expected-result-and-status}

Ces déclencheurs, filtres de champs et commandes de délai sont disponibles dans le moteur local. Une exécution doit correspondre à un événement accepté satisfaisant les critères, sous réserve du délai et de l’activation. La validation propre au fournisseur nécessite toujours votre vérification LIVE réelle.

## Récupération {#recovery}

Si une recette échoue, revenez à une seule action de journalisation, examinez la charge utile et simplifiez temporairement les conditions. Ne désactivez pas les limites sur une diffusion chargée pendant l’enquête. Les tests audio, points, HTTP et plugins peuvent produire des effets réels. Consultez la [configuration audio](../plugins/audio.md), les [variables](variables.md) et les [diagnostics d’exécution](../preferences/troubleshooting.md) avant d’ajouter ces dépendances.

Essayez interactivement avant de toucher à votre vraie configuration :

<DemoFrame scenario="automation" locale="fr" panel="automation" title="Essayez l'espace des automatisations" />

<TourFrame id="automationEventChat" locale="fr" title="Guide interactif : Événements de chat et commandes" />

<TourFrame id="automationEventGift" locale="fr" title="Guide interactif : Événements de cadeau" />

<TourFrame id="automationEventSocial" locale="fr" title="Guide interactif : Événements sociaux" />

<TourFrame id="automationEventRoom" locale="fr" title="Guide interactif : Événements de salle" />

<TourFrame id="automationActionHttp" locale="fr" title="Guide interactif : Actions webhook (HTTP)" />

<TourFrame id="automationActionVars" locale="fr" title="Guide interactif : Variables dans les actions" />
