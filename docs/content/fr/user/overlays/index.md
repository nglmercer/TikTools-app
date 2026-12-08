---
title: "Préparer des incrustations pour OBS"
docId: "user.overlays.index"
translationKey: "user.overlays.index"
locale: fr
audience: "user"
featureStatus: "available"
contentStatus: "reviewed"
sourceLocale: "en"
sourceRevision: "c2608142bd2ac49f50365f49d3582e49c24894023d05486cd43a3b6972094dfc"
translationRevision: "bf0dc8823ec1fa62512fd8df82bb3466adfb9513c10adff8c35db6d4208da259"
order: 10
---

# Préparer des incrustations pour OBS {#prepare-overlays-for-obs}

## Objectif et prérequis {#goal-and-prerequisites}

Concevez un widget lisible, examinez son aperçu et connectez sa source navigateur à OBS. Il faut TikTools en cours d’exécution, la capacité de passerelle d’incrustation et OBS sur le même ordinateur pour l’adresse de bouclage par défaut. La sortie en direct nécessite aussi l’événement entrant concerné ou une source de classement configurée.

<DocCallout title="Vérifiez d’abord le design dans l’aperçu" tone="tip">

Utilisez l’éditeur d’exemple pour apprendre les commandes avant de configurer une diffusion. Son aperçu fictif aide à évaluer l’apparence ; il ne prouve ni la diffusion LIVE réelle ni la réception dans OBS.

</DocCallout>

## Concevoir et prévisualiser {#design-and-preview}

<DocSteps>

1. **Choisissez un document de widget.** Ouvrez **Incrustations**, lisez l’état de la passerelle et choisissez un document, ou créez-en un depuis un modèle de départ (abonnement, cadeau, chat, partage, abonnement payant, mentions J’aime, classement ou révélation).
2. **Rendez-le lisible.** Modifiez le modèle — HTML avec des classes Tailwind et des valeurs telles que `{{name}}` ou `{{count}}` (les boutons d’insertion aident) — et les options de comportement (durée visible, limites ou classement). Vérifiez le contraste et la taille du texte à votre résolution réelle de diffusion.
3. **Examinez l’aperçu et enregistrez.** L’aperçu rejoue des événements exemples avec le vrai moteur de rendu. **Enregistrer** valide et compile le modèle ; les problèmes s’affichent dans le panneau. Changer de document avec des modifications non enregistrées demande de les abandonner.

</DocSteps>

<DemoFrame scenario="overlays" locale="fr" panel="overlays" title="Essayer les commandes de design des incrustations" />

<DocSteps>

1. **Copiez la source.** Dans le panneau **URL de la source navigateur**, utilisez **Copier l’URL** pour obtenir l’URL utilisable. L’URL affichée masque son identifiant secret ; gardez l’URL copiée privée.
2. **Ajoutez-la à OBS.** Créez une source navigateur OBS et collez l’URL copiée. Gardez TikTools actif et validez un événement pertinent avant de vous y fier pendant une diffusion.

</DocSteps>

La passerelle par défaut est `127.0.0.1:17452`. Une URL de bouclage désigne l’ordinateur exécutant la source navigateur ; la copier sur un autre ordinateur ne permet donc pas automatiquement d’atteindre cet hôte. Les widgets de classement nécessitent aussi un identifiant de classement sélectionné ; consultez l’[état des classements](../points/rankings.md).

## Sauvegarder dans le Cloud {#use-the-cloud-library}

L’édition se fait toujours en local. Le bouton **Sauvegarder dans le cloud** de l’éditeur stocke une copie du code source du document (titre, comportement et modèle) comme une nouvelle révision cloud. Le cloud n’édite ni n’exécute jamais les modèles ; il conserve uniquement des sauvegardes restaurables sur un autre ordinateur depuis la bibliothèque Cloud.

La restauration d’une sauvegarde (depuis **Mes overlays** dans la bibliothèque Cloud, directement ou via un paquet) crée un nouveau document local au contenu identique. L’hôte revalide le modèle à la restauration : une sauvegarde qui ne compile plus est signalée au lieu de se briser silencieusement.

- **Images** importe un fichier PNG, JPG ou WebP de 1 octet à 512 Kio et indique l’identifiant de la nouvelle image avec sa taille. Dans l’éditeur, un élément **Ajouter une image** prend cet identifiant, et **Utiliser la dernière image importée** le renseigne pour vous.
- **Vérification de paquet** prend un identifiant de paquet et **Vérifier** liste chaque plugin, modèle, profil ou overlay qu’il contient comme Prêt, Manquant, Non installable, Modifié depuis le paquetage ou Aucun registre actif. La vérification n’applique rien. Si elle indique que le paquet peut être appliqué sur ce PC, **Appliquer le paquet** l’exécute étape par étape ; **Arrêter après cette étape** l’interrompt et **Progression de l’application** montre chaque étape comme En attente, En cours, Terminé, Échec, Ignoré ou Interrompu. Après une interruption, vérifiez avant de réessayer, puis utilisez **Effacer cet enregistrement** pour supprimer le journal.
- **Sauvegarder** copie uniquement le code source du document. Les images des modèles sont des images d’événement dynamiques (illustrations de cadeaux et avatars) : rien d’autre à téléverser.

## Résultat attendu et état {#expected-result-and-status}

Les documents locaux, commandes de passerelle et sauvegardes Cloud conditionnées aux capacités sont disponibles. Validez le widget dans OBS et confirmez la sortie LIVE réelle sur le système d’exploitation prévu.

## Récupération {#recovery}

En l’absence de sortie, vérifiez l’état de la passerelle, les identifiants secrets, l’URL de source et le document sélectionné. Si l’aperçu est vide, enregistrez à nouveau le document pour que l’hôte le recompile. Signalez les erreurs de passerelle via les [diagnostics](../preferences/troubleshooting.md).

<DocCallout title="L’URL de source contient un identifiant secret" tone="warning">

Ne publiez jamais son jeton dans des captures d’écran ou des demandes d’assistance. Utilisez l’identifiant propre au widget de l’URL générée et vérifiez la réception avec un événement anodin sur la source OBS prévue.

</DocCallout>

## Détails de fonctionnement {#operational-details}

Installez le plugin Event Gateway séparément, activez-le et vérifiez son exécution avant d’ajouter des sources OBS LIVE. Les états guident la récupération : missing → installer ; disabled → activer/vérifier la disponibilité ; stopped → démarrer ; credentialUnavailable → redémarrer une fois ; assetsMissing → réparer/reconstruire les ressources de widgets empaquetées ; starting → réessayer brièvement ; unreachable → vérifier le port et le service de bouclage. Un état prêt ou un aperçu local ne prouvent ni un événement LIVE réel ni la réception dans OBS.

<TourFrame id="overlay" locale="fr" title="Guide interactif : Overlays" />

<TourFrame id="overlayObs" locale="fr" title="Guide interactif : Overlay vers OBS" />
