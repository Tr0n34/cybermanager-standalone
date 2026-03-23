# Feature ID: F-004

## Nom

Gestion des abonnements

## Contexte

Le cybercafe propose des abonnements donnant droit a une duree d'utilisation du cybercafe selon une formule definie.

## Acteurs

- Administrateur
- Employe du cybercafe

## Objectif

Permettre de definir des offres d'abonnement avec un prix et une duree de connexion incluse.

## Ameliorations integrees

- ajout d'un service applicatif dedie aux offres d'abonnement
- exposition d'une recherche REST avec filtre par libelle et statut
- standardisation de la duree incluse en `includedMinutes`
- ajout d'une TVA editable sur les offres d'abonnement avec valeur initiale `20%`
- ajout d'une page Angular de gestion des offres avec modele et service API dedies
- ajout de la suppression des offres
- refonte de l'ecran en mode liste compacte
- filtres instantanes et pagination avec taille de page configurable
- normalisation recente de l'ecran CRUD avec bouton `Filtres`, panneau `filters-grid collapsible` anime et bouton principal `Creer une nouvelle offre`
- suppression du bouton `Nouvelle` du panneau de droite pour garder une action de creation unique et visible
- alignement a gauche de la barre `Filtres` / creation pour harmoniser l'ecran avec les autres CRUD frontend
- remplacement du flux de creation par une modale dediee
- remplacement du flux d'edition par une modale dediee quasi identique a la creation
- positionnement des messages de succes et d'erreur a droite des boutons d'action generaux

## Bounded context

- subscription

## Regles metier

- une offre d'abonnement possede un nom
- une offre d'abonnement possede un prix
- une offre d'abonnement possede une duree de connexion incluse
- une offre d'abonnement peut etre active ou inactive
- une offre d'abonnement possede un taux de TVA editable utilise par les factures
- une offre inactive ne peut plus etre vendue
- les abonnements vendus doivent conserver les informations de l'offre au moment de la vente
- les abonnements achetes par un meme client sont cumulables

## Backend

### Cas d'usage
- CreateSubscriptionOffer
- UpdateSubscriptionOffer
- ActivateSubscriptionOffer
- DeactivateSubscriptionOffer
- DeleteSubscriptionOffer
- SearchSubscriptionOffers
- GetSubscriptionOfferDetails

### Domain
- SubscriptionOffer
- SubscriptionOfferId
- Money
- SubscriptionOfferStatus

### Application
- CreateSubscriptionOfferUseCase
- UpdateSubscriptionOfferUseCase
- ActivateSubscriptionOfferUseCase
- DeactivateSubscriptionOfferUseCase
- SearchSubscriptionOffersUseCase
- GetSubscriptionOfferDetailsUseCase
- SubscriptionOfferView

### Infrastructure
- SubscriptionOfferJpaEntity
- SubscriptionOfferJpaRepository
- SubscriptionOfferRepositoryAdapter

### API
- GET /api/subscription-offers
- GET /api/subscription-offers/{id}
- POST /api/subscription-offers
- PUT /api/subscription-offers/{id}
- DELETE /api/subscription-offers/{id}
- PUT /api/subscription-offers/{id}/activate
- PUT /api/subscription-offers/{id}/deactivate

### Parametres et comportements API
- `GET /api/subscription-offers` accepte `term` et `status`
- les DTO d'entree et de sortie exposent `name`, `price`, `includedMinutes` et `status`
- les DTO d'entree et de sortie exposent aussi `vatRatePercent`
- les routes d'ecriture exigent un bearer token et restituent l'offre courante apres traitement
- les erreurs metier exposees par les routes d'ecriture suivent un contrat stable exploitable par le frontend

## Frontend

### Ecrans
- liste des abonnements
- detail abonnement
- creation abonnement
- edition abonnement
- navigation depuis le shell principal vers l'ecran abonnements

### Composants
- subscription-offers-table
- subscription-offer-form
- duration-display
- offer-status-badge

### Navigation et comportements UI
- la liste des offres se charge a l'ouverture
- le filtrage par libelle et statut est immediat et client side
- la taille de page est configurable et la pagination garde le meme flux utilisateur
- le tableau reste compact pour afficher davantage d'offres dans une hauteur reduite
- le bouton `Creer une nouvelle offre` reste visible en haut de page a cote du bouton `Filtres`
- le bloc `Filtres` et le bouton de creation restent alignes a gauche
- le panneau de filtres adopte la meme animation d'ouverture / fermeture que les autres ecrans CRUD frontend
- l'edition d'une offre recharge le formulaire dans une modale de modification
- la creation se fait dans une modale qui se ferme a l'annulation ou a l'enregistrement
- les modales de creation et de modification gardent une seule action `Annuler` en bas de formulaire
- apres creation, la liste est rechargee dans un etat de filtres permettant de voir l'offre ajoutee
- apres edition, changement de statut ou suppression, la liste est rechargee
- l'utilisateur reste sur le meme ecran apres action avec retour immediat sur la liste mise a jour
- les messages d'erreur et de succes restent visibles dans la barre d'actions, a droite des boutons generaux
- la duree incluse est saisie et affichee en minutes pour rester coherente avec l'API
- la TVA est visible et editable depuis la liste et les modales avec une valeur par defaut de `20%`
- les ecrans qui vendent ou resumment un abonnement doivent rappeler que les abonnements se cumulent
- les ecrans qui consomment les offres actives dans des modales ou panneaux operationnels doivent relire ces offres a l'ouverture pour prendre en compte les modifications recentes
- `Precedent` et `Suivant` n'apparaissent que si plusieurs pages existent

## Criteres d'acceptation

- un abonnement peut etre cree avec un prix et une duree
- un abonnement peut etre cree ou modifie avec un taux de TVA
- un abonnement inactif ne peut plus etre vendu
- la liste affiche le prix et la duree
- les offres sont triables et filtrables
- le bouton de creation et les actions de liste sont operationnels dans l'UI
- une offre peut etre supprimee depuis l'ecran d'edition
