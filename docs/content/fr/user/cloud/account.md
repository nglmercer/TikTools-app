---
title: "Se connecter à son compte Cloud"
docId: "user.cloud.account"
translationKey: "user.cloud.account"
locale: fr
audience: "user"
featureStatus: "available"
contentStatus: "reviewed"
sourceLocale: "en"
sourceRevision: "287187cd5b4cfe9b54a32b812529b8ab726900984bb6f56b198dab3bfa369c09"
translationRevision: "9c8141ec41700b821eef32f6a5a8cd6489cd7243975b996a81df59c4099043cf"
order: 10
---

# Se connecter à son compte Cloud {#sign-in-to-your-cloud-account}

## Objectif et prérequis {#goal-and-prerequisites}

Connecter l’application de bureau à son service Cloud configuré pour les opérations de catalogue et de collaboration liées au compte. Il faut un accès réseau, un navigateur système et un coffre d’identifiants du système d’exploitation fonctionnel. L’édition locale reste utile sans Cloud ; une session Cloud n’authentifie pas votre connexion TikTok LIVE.

## Se connecter et vérifier l’identité {#sign-in-and-verify-identity}

1. Ouvrez **Settings → Account**. Lisez l’état actuel avant de démarrer une nouvelle connexion.
2. Sélectionnez **Sign in**. Le bureau démarre un récepteur de rappel local et ouvre la page de connexion configurée dans le navigateur système.
3. Terminez le parcours de connexion du service et revenez à TikTools. Si le navigateur ne s’est pas ouvert, utilisez l’URL de connexion affichée par l’application pour cette tentative. Traitez cette URL comme privée et ne la publiez pas.
4. Attendez que l’état du compte indique une connexion établie. Confirmez le nom ou l’adresse électronique affichés avant d’ouvrir un catalogue privé ou une équipe.
5. Ouvrez la section des diagnostics de Account si l’état signale une erreur. Utilisez **Cancel** pour abandonner une tentative inachevée plutôt que de laisser plusieurs tentatives actives.
6. Après utilisation d’un ordinateur partagé, sélectionnez **Sign out** et vérifiez le changement d’état du compte.

L’hôte natif gère le jeton de session. Il stocke les identifiants via le coffre du système d’exploitation et ne conserve dans l’interface qu’un état non secret. Aucun repli vers un fichier en clair n’existe lorsque le stockage sécurisé est indisponible. Un dossier de données copié ne constitue pas une session connectée portable.

## Sauvegarder dans votre compte {#back-up-to-your-account}

Une fois connecté, **Settings → Account** affiche le panneau **Sauvegarde et restauration**. Il enregistre vos règles, profils, réglages et fichiers cloud dans votre compte afin de les restaurer sur un autre appareil, et il comporte deux onglets : **Dans le cloud** et **Sur ce PC**.

1. Dans **Dans le cloud**, gardez le nom proposé ou saisissez le vôtre, puis choisissez **Enregistrer dans le cloud**. La sauvegarde apparaît dans la liste avec sa date, sa taille et son contenu.
2. Pour conserver une copie sur ce PC, ouvrez **Sur ce PC** et choisissez **Exporter le fichier**, qui télécharge vos données cloud actuelles sous forme de fichier `.json`. **Choisir un fichier…** charge un tel fichier, montre son contenu et vous permet soit de l’**Enregistrer dans mon compte** sous un nom, soit de le restaurer directement.
3. Chaque sauvegarde enregistrée peut être téléchargée, restaurée ou supprimée. **Restaurer une sauvegarde** indique d’abord combien d’enregistrements, de documents et de fichiers seront importés, et rien ne change tant que vous ne confirmez pas avec **Restaurer maintenant**. La suppression demande confirmation et est irréversible.
4. Surveillez les jauges **Forfait et stockage** (Espace de travail, Ressources, Overlays et Sauvegardes). Chacune compare un nombre d’éléments et l’espace utilisé aux limites de votre forfait. Quand le nombre de sauvegardes atteint sa limite, l’enregistrement est désactivé jusqu’à ce que vous en supprimiez une.

Une sauvegarde ne contient jamais de secrets, de cookies ni l’historique local du flux. Elle ne remplace pas la copie faite application fermée décrite dans [Sauvegarder et restaurer le travail local](../preferences/backups.md).

## Résultat attendu et état {#expected-result-and-status}

La connexion native, la restauration et la déconnexion sont disponibles dans les hôtes compilés avec l’authentification Cloud. Un compte configuré peut être restauré au redémarrage et revalidé auprès du service. Un hôte non configuré ou non pris en charge ne se corrige pas en saisissant un autre cookie TikTok.

La disponibilité de la connexion au service et la validation réelle du fournisseur/de la plateforme dépendent du service déployé et de votre machine. Une validation locale ne prouve pas que tous les parcours de connexion en production fonctionnent.

## Récupération {#recovery}

Pour une tentative annulée ou expirée, lancez une nouvelle connexion après avoir fermé l’ancienne. En cas d’erreur réseau ou de service, conservez le code de diagnostic et réessayez après rétablissement. Pour une erreur de coffre d’identifiants, rétablissez le stockage sécurisé du système ; ne collez pas de jeton porteur dans les paramètres ou un message d’assistance. Consultez [Changes](changes.md) pour la synchronisation explicite et la [collaboration](collaboration.md) pour les autorisations d’accès distinctes.

## Détails de fonctionnement {#operational-details}

La déconnexion supprime les identifiants locaux et le contexte avant une tentative de révocation serveur au mieux. L’UI déconnectée confirme la suppression locale, pas la révocation distante en cas de panne réseau. Utilisez l’administration des sessions du service si elle existe. Exportez Diagnostics avant déconnexion/changement d’un compte connu : cet historique UI est effacé. Cookies TikTok et sessions d’hôte distant sont des identités distinctes.

## Opérations en ligne de commande {#command-line-operations}

Chaque opération de ce guide est aussi disponible depuis la CLI — hors ligne, scriptable et adaptée aux agents. Les lignes d'usage sont la syntaxe du parseur et restent en anglais dans toutes les langues.

<!--@include: ../../../../.generated/cli-domain-cloud.fr.md-->

Consultez la [référence complète des commandes](../../developer/cli.md) pour les conventions, la sortie JSON et les marqueurs d’opérations destructives.
