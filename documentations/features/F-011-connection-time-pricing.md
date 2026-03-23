# Feature ID: F-011

## Nom

Configuration des tarifs d'usage dans le temps

## Contexte

Le cybercafe doit pouvoir faire evoluer le prix du temps de connexion sans modifier le code. Le tarif unique actuel n'est pas suffisant car l'exploitant veut definir plusieurs plages de duree avec un prix associe.

## Acteurs

- Administrateur

## Objectif

Permettre la gestion d'une grille de tarifs de connexion basee sur des plages de duree exprimees en heures, minutes et prix.

## Ameliorations integrees

- ajout d'une API complete de lecture et de mise a jour de la grille active
- factorisation de la grille dans le domaine `sales` via `ConnectionPricingRule`
- reutilisation de la meme grille par la vente de temps et les vues de suivi et d'historique
- ajout d'une page Angular dediee a la saisie et a l'edition des paliers
- ajout d'une TVA editable sur chaque palier de connexion avec valeur initiale `20%`
- ajout recent d'un panneau lateral d'ajout de plage, ouvert via un bouton sous le titre et referme par defaut avec animation legere
- ajout recent d'une modale de calcul de tarif de connexion a partir du temps saisi et de la grille courante
- ajout recent d'une edition explicite par ligne via un bouton `Modifier`, sans champs saisissables en permanence dans la grille active
- ajout recent d'un message visible en haut de page tant que la grille a ete modifiee sans etre encore validee
- alignement recent du libelle d'action sur `Valider la grille`
- affichage conditionnel du bouton `Retour aux ventes` uniquement si l'ecran a ete ouvert depuis `Ventes`
- alignement des actions principales a gauche avec `Rafraichir`, `Enregistrer` et ajout de ligne via modale
- remplacement du formulaire inline d'ajout de palier par une modale d'ajout
- ajout d'un filtre local sur la grille par duree ou prix, reactive a la saisie
- suppression des valeurs par defaut en dur dans la modale d'ajout de palier
- blocage explicite des flux session dependants tant qu'aucun tarif de connexion n'est declare
- simplification recente de l'ecran autour du bloc central `Grille Tarifaire`, sans filtre dedie sur cette page
- positionnement recent des messages d'etat dans la barre d'actions, a cote du dernier bouton, sans deplacer les cadres principaux

## Bounded context

- sales
- session

## Regles metier

- une plage de tarif contient une duree exprimee en heures et minutes
- une plage de tarif contient un prix
- une plage de tarif contient un taux de TVA editable
- une duree doit etre strictement positive
- un prix doit etre strictement positif
- une duree ne peut etre definie qu'une seule fois dans la grille
- la grille tarifaire est ordonnee par duree croissante
- la grille tarifaire est la source de verite pour la vente de temps
- la meme grille tarifaire est la source de verite pour la facturation d'une session journaliere
- la facturation doit reutiliser les plages configurees au moment du calcul
- pour une duree superieure aux paliers disponibles, le calcul additionne les periodes en reutilisant les paliers autant de fois que necessaire
- le reliquat final non exact est arrondi a la periode minimale payable restante, de sorte que toute periode entamee soit facturee
- exemple avec une grille `1 h = 3 EUR` et `10 min = 0.5 EUR` :
- `8 h 13` facture `8 x 1 h + 2 x 10 min`
- `9 h 13` facture `9 x 1 h + 2 x 10 min`
- lorsqu'une session est arretee, le montant affiche dans `Sessions du jour` doit additionner le cout du temps de connexion et les achats produits du jour du client

## Backend

### Cas d'usage

- ConfigureConnectionPricing
- GetCurrentConnectionPricing
- CreateConnectionTimeSale
- StopSession

### Domain

- ConnectionPricingRule
- Money

### Application

- ConfigureConnectionPricingCommand
- GetCurrentConnectionPricingQuery
- ConnectionPricingView
- SalesApplicationService
- SessionApplicationService
- SessionView

### Infrastructure

- ConnectionPricingJpaRepository
- ConnectionPricingRepositoryAdapter

### API

- GET /api/pricing/connection-time
- PUT /api/pricing/connection-time

### Contrats API attendus
- `GET /api/pricing/connection-time` retourne une collection de paliers ordonnee avec `hours`, `minutes`, `durationMinutes` et `price`
- `GET /api/pricing/connection-time` retourne aussi `vatRatePercent`
- `PUT /api/pricing/connection-time` remplace la grille active complete a partir d'une collection de paliers
- les vues session exposees par `/api/sessions/current` et `/api/sessions/day` retournent aussi `calculatedPrice` pour le temps et `totalAmountDue` pour la somme `temps + achats produits du jour`

## Frontend

### Ecrans

- ecran ventes avec resume de la grille active
- ecran dedie de configuration des tarifs temps

### Composants

- connection-pricing-page
- pricing-tier-form
- pricing-tier-table

### Navigation et comportements UI

- l'utilisateur accede a l'ecran dedie depuis le menu principal ou depuis l'ecran ventes
- l'ecran de configuration permet d'ajouter une plage via une modale dediee
- chaque champ de saisie possede un label explicite
- apres ouverture de la modale d'ajout, les champs sont vides et doivent etre renseignes explicitement
- la grille active s'affiche immediatement apres chargement
- l'utilisateur peut retirer une plage avant enregistrement
- l'utilisateur peut valider l'ensemble de la grille en une action
- la page affiche aussi le total en minutes de chaque palier pour faciliter le controle
- les messages de succes et d'erreur sont affiches dans la barre d'actions, a cote du dernier bouton, sans provoquer de decalage vertical du contenu principal
- les actions principales restent alignees a gauche
- la modale `Ajouter une ligne` est fermee par defaut et son ouverture / fermeture reste fluide
- un bouton `Calculer un tarif de connexion` ouvre une modale de simulation sans modifier la grille
- la simulation frontend doit reprendre la meme logique de couverture minimale que le backend pour une duree non exactement couverte par un palier
- la grille active affiche les durees et prix en lecture seule tant qu'une ligne n'est pas explicitement en mode edition
- chaque ligne de la grille affiche et permet de modifier la TVA du palier
- lorsqu'une plage est ajoutee, modifiee ou retiree, l'ecran doit indiquer clairement que la grille n'est pas encore validee
- le bouton d'action `Ajouter une ligne` est place dans le bloc `Grille Tarifaire`, ouvre la modale d'ajout et un bouton `Annuler` dans la modale permet de la refermer
- si aucun tarif n'est configure, l'arret ou le paiement d'une session remonte une erreur explicite et ne calcule rien par defaut
- l'action `Retour aux ventes` n'est visible que si la navigation provient de l'ecran `Ventes`
- dans l'ecran `Sessions`, la colonne `A payer` apparait entre `Credit` et `Debut`
- lorsqu'une session en cours est arretee, elle passe dans `Sessions du jour` avec le total calcule a partir du temps de connexion et des achats produits

## Criteres d'acceptation

- un administrateur peut ajouter une plage de 30 minutes avec un prix
- un administrateur peut definir ou modifier la TVA d'un palier de connexion
- un administrateur peut ajouter une plage de 1 heure avec un prix
- un administrateur peut enregistrer plusieurs plages dans la meme grille
- un administrateur voit immediatement quand la grille a ete modifiee mais pas encore validee
- la vente de temps utilise la grille configuree
- l'arret d'une session journaliere utilise la meme grille configuree
- l'ecran ventes affiche la grille active et renvoie vers l'ecran dedie de configuration
- la lecture de la grille active est possible sans modification
- un administrateur peut simuler un cout de connexion pour une duree arbitraire sans enregistrer de changement
- l'ecran sessions affiche le total `temps + achats produits` apres arret d'une session
