---
title: "Lire et examiner le flux LIVE"
docId: "user.live.feed"
translationKey: "user.live.feed"
locale: fr
audience: "user"
featureStatus: "available"
contentStatus: "reviewed"
sourceLocale: "en"
sourceRevision: "38ebbb3d3772780eaf134a9b1c317faf1c13d117aa55a83c732a4ddab580497c"
translationRevision: "b4369dc30f3f44bed9576ff80e8ac87da73ffeaa858bc38b4ae251150730fc30"
order: 20
---

# Lire et examiner le flux LIVE {#read-and-inspect-the-live-feed}

## Objectif et prérequis {#goal-and-prerequisites}

Trouver un événement, examiner ses champs et distinguer un affichage en pause d’une salle déconnectée. Commencez avec une [connexion LIVE](connections.md), ou utilisez les événements déjà présents dans le flux actuel. Le flux est une vue de travail bornée, pas un enregistrement complet d’une diffusion.

## Examiner l’activité {#inspect-activity}

1. Ouvrez **Live feed** et confirmez le créateur actif dans l’état de connexion.
2. Choisissez un filtre d’événements : tous, discussions, cadeaux, mentions J’aime, abonnements, arrivées ou autres activités sociales. Combinez-le avec la recherche pour trouver un auteur, un message, un nom de cadeau ou un identifiant exact de cadeau.
3. Sélectionnez **Pause** pour arrêter le défilement automatique pendant la lecture. Les événements peuvent continuer à arriver et le compteur de non lus augmenter. Cette commande ne déconnecte pas TikTok et ne suspend pas les automatisations.
4. Sélectionnez un événement pour ouvrir son inspecteur. Lisez son type et les détails disponibles avant de choisir les champs d’automatisation. Tous les événements ne contiennent pas de texte de discussion, d’informations de cadeau ou d’identité de spectateur.
5. Sélectionnez le nom ou l’avatar d’un spectateur pour examiner son profil suivi. Utilisez la commande de l’inspecteur si le panneau de détails est masqué.
6. Sélectionnez **Resume** ou le bouton d’accès aux événements non lus pour revenir à l’activité entrante. Effacez la recherche et choisissez tous les événements pour vérifier que de l’activité arrive.

Utilisez autant que possible les commandes libellées avec le focus clavier. Suspendre le défilement aide lorsque le mouvement gêne la lecture. Un avatar absent est remplacé par des initiales ; une image n’est pas nécessaire pour identifier un spectateur.

Les lignes de chat, de chat d’émoticônes et de cadeaux peuvent afficher les badges **MOD** ou **SUB** lorsque TikTok indique que leur auteur est modérateur ou abonné du créateur actuel. Une ligne sans badge ne prouve pas l’état inverse, car la plateforme peut omettre une valeur inconnue. Les filtres d’automatisation peuvent inspecter `event.user.isModerator` et `event.user.isSubscriber` ; une valeur `null` ou absente signifie inconnu, pas faux.

## Résultat attendu et état {#expected-result-and-status}

Le filtrage et l’inspection sont disponibles. Lors d’un trafic important, l’interface peut afficher une fenêtre de rendu limitée et signaler des événements d’interface abandonnés. Ces indicateurs concernent l’affichage ; n’utilisez pas le nombre de lignes visibles comme total comptable. [Analytics](../points/statistics.md) interroge séparément les agrégats persistants.

## Récupération {#recovery}

Si le flux est vide, retirez les filtres, reprenez le défilement et vérifiez l’état de connexion. Une salle calme peut fonctionner normalement. La reconnexion au même créateur conserve le contexte ; changer de créateur le modifie. **Clear** vide le flux de travail sans réinitialiser les points ou les statistiques. Examinez les indicateurs de perte via les [diagnostics](../preferences/troubleshooting.md), sans supposer que toutes les lignes manquantes à l’affichage sont des événements distants perdus.

<DemoFrame scenario="feed" locale="fr" title="Démo : flux" />

## Détails de fonctionnement {#operational-details}

Cette version conserve au plus 300 événements affichés et en prépare jusqu’à 900 en attendant la présentation. Elle retire d’abord la plus ancienne ligne autre qu’un cadeau, puis les cadeaux seulement lorsqu’il ne reste aucun autre type. Un cadeau ancien peut donc survivre à un chat récent. Suspendre le défilement n’arrête pas l’entrée et ne garantit pas la conservation. Les filtres ne récupèrent pas les lignes retirées ; une perte ne permet pas de rejouer points ou actions.
