# Feature ID: F-020

## Nom

Paiement de session arretee et ventes rattachees a la session

## Contexte

Une session arretee reste un moment critique du flux comptoir : le personnel doit pouvoir vendre un produit ou un abonnement a la session arretee, puis regler la session avec un calcul final coherent. Les erreurs sur cette zone ont un impact direct sur l'encaissement et la lisibilite des achats du client.

## Acteurs

- Employe du cybercafe

## Objectif

Permettre, apres arret d'une session, d'ajouter des ventes rattachees a cette session et de regler la session dans une modale qui recalcule immediatement le montant final.

## Bounded context

- session
- sales
- subscription
- customer
- debt

## Regles metier

- une session arretee mais non payee peut encore recevoir une vente produit rattachee a la session
- une session arretee mais non payee peut encore recevoir une vente d'abonnement rattachee a la session
- une vente rattachee a la session doit apparaitre dans le detail des achats de la session
- une vente rattachee a la session doit recalculer les montants visibles dans `A payer`
- les montants visibles dans `A payer` excluent les lignes passees en dette
- deux lignes produit strictement identiques du detail de session peuvent etre fusionnees par glisser-deposer, y compris en dette
- une ligne produit du detail de session peut augmenter sa quantite via un bouton `+` sans rouvrir la modale de vente
- les lignes en dette de meme nature sont regroupees visuellement dans le detail de session avec une quantite explicite
- si un abonnement ajoute des minutes a une session, ces minutes couvrent le temps consomme de la session meme si celle-ci a commence comme session journaliere
- si un abonnement rattache a la session est passe en dette, son prix sort du `A payer` immediat mais les minutes ajoutees restent acquises
- si un abonnement rattache a la session est supprime, ses minutes sont retirees et le montant connexion doit etre recalcule en consequence
- la modale de paiement d'une session arretee peut ajouter un ou plusieurs abonnements
- lorsqu'un abonnement est ajoute pendant le paiement :
  - le prix de l'abonnement s'ajoute au montant final a payer
  - les minutes incluses couvrent d'abord le depassement eventuel
  - le temps de depassement couvert n'est plus facture comme connexion
  - le credit final du client abonne doit retirer le temps deja consomme au-dela de l'ancien credit
- une vente ou un paiement ne doit pas utiliser une liste locale obsolete d'offres ou de produits si le catalogue a ete modifie
- le paiement ou l'arret d'une session ne doit jamais inventer un tarif de connexion par defaut
- si la grille tarifaire de connexion est absente, le paiement et l'arret doivent echouer avec un message explicite

## Backend

### Cas d'usage

- CreateProductSale
- CreateSubscriptionSale
- DeleteSubscriptionSale
- PaySession
- GetCustomerDetails

### API

- POST /api/sales/products
- POST /api/sales/subscriptions
- DELETE /api/sales/{id}/subscription-session
- POST /api/sessions/{id}/pay

### Contraintes API attendues

- les ventes rattachees a une session portent `customerId` et `sessionId`
- le paiement de session accepte `amountPaid`, `subscriptionOfferIds`, `createSubscriptionDebt`
- le backend reste la source de verite du calcul final et du credit restant

## Frontend

### Ecrans

- ecran `Sessions`
- modale `Vendre un produit`
- modale `Vendre un abonnement`
- modale `Regler la session`

### Comportements UI

- l'ouverture de la modale produit recharge le catalogue produit actif
- l'ouverture de la modale abonnement recharge les offres actives
- l'ouverture de la modale de paiement recharge les offres actives
- la modale de paiement affiche un recapitulatif de calcul :
  - credit client disponible
  - temps depasse avant ajout
  - minutes ajoutees par les abonnements selectionnes
  - temps depasse apres ajout
  - montant connexion
  - montant achats session
  - montant des abonnements a encaisser
  - total final
- le montant regle conseille est synchronise avec le total final recalcule
- si un abonnement a ete ajoute a la session avant paiement, il doit etre visible dans les achats de la session
- si un abonnement est retire avant paiement, le detail et le total doivent etre recalcules
- le montant connexion affiche dans la modale de paiement provient de l'etat backend de la session, jamais d'un multiplicateur frontend code en dur
- le detail de session affiche un cadre commentaire a droite, plus haut et visuellement rapproche des actions de ligne
- le detail de session garde des lignes d'achats de hauteur stable, meme quand une seule ligne est affichee
- le detail de session affiche une colonne `Quantite` avant le montant
- les actions compactes locales utilisent un bouton `-` rouge pour supprimer et un bouton `+` vert pour ajouter une unite

### Vigilances d'implementation

- ne pas masquer la possibilite d'ajouter un abonnement dans la modale de paiement a cause d'une condition frontend trop restrictive
- ne pas supposer qu'un client est deja `SUBSCRIBER` pour afficher ou recalculer un ajout d'abonnement au paiement
- recharger le detail client apres vente, suppression ou fusion pour refleter immediatement les lignes rattachees a la session
- ne jamais recalculer le credit abonnement en fonction du statut dette de la vente ; la dette ne change que le montant a encaisser maintenant

## Criteres d'acceptation

- apres arret d'une session, une vente produit peut etre enregistree depuis le detail de session
- apres arret d'une session, une vente d'abonnement peut etre enregistree depuis le detail de session
- toute vente enregistree apparait ensuite dans les achats de la session
- deux lignes produit identiques peuvent etre regroupees depuis le detail sans quitter l'ecran
- une ligne produit peut voir sa quantite augmentee depuis le detail de session
- les lignes en dette identiques sont regroupees visuellement avec leur quantite
- la modale de paiement permet d'ajouter un abonnement
- le total final de la modale de paiement est recalcule immediatement apres ajout ou retrait d'abonnement
- le temps de depassement couvert par l'abonnement n'est plus facture comme connexion
- le prix de l'abonnement reste bien ajoute au montant final a regler
- si l'abonnement est marque en dette, son prix est exclu du total immediat a regler mais le credit session reste applique
- sans grille tarifaire configuree, l'utilisateur ne peut ni arreter ni regler une session et voit une erreur explicite
