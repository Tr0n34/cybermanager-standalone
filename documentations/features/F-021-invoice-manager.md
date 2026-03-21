# Feature ID: F-021

## Nom

Gestion des factures.

## Contexte

Le cybercafe doit pouvoir retrouver et consulter les factures associees aux ventes deja formalisees. Cette premiere livraison ouvre un ecran dedie de gestion des factures avec recherche ciblee et consultation detaillee.

## Acteurs

- Administrateur
- Utilisateur

## Objectif

Permettre la recherche et la consultation des factures par numero, client et date d'edition, ainsi que la creation manuelle depuis un ecran dedie accessible dans `Administration > Factures`.

## Bounded context

- customer
- reporting
- sales

## Regles metier

- une facture est rattachee a une vente finalisee
- une facture possede un numero unique
- une facture conserve le detail de ses lignes et son total
- le detail d'une facture est consultable sans repasser par la vente d'origine
- la creation manuelle d'une facture se fait en modale, jamais dans un cadre lateral
- la creation manuelle permet de rechercher un client existant par autocompletion
- si un abonne est reconnu automatiquement, la modale charge ses achats connus les plus recents pour aider a preparer la facture
- la creation manuelle permet de saisir plusieurs lignes produit avec `libelle`, `quantite`, `prix HT`, `TVA` et `prix total`
- les libelles sont precharges a partir des produits selectionnes, tout en restant ajustables si necessaire
- l'emetteur reprend les informations de la societe et le destinataire celles du client facture
- la facture conserve et affiche le detail `HT`, `TVA` et `TTC` par ligne et au global
- si aucun client existant n'est selectionne, la saisie manuelle nom / prenom reste possible
- l'annulation et la reedition PDF restent disponibles depuis le detail

## Backend

### Cas d'usage
- UC-1 Rechercher des factures par numero, client ou periode d'edition
- UC-2 Consulter le detail d'une facture
- UC-3 Creer manuellement une facture
- UC-4 Annuler une facture
- UC-5 Reediter un PDF de facture

### Domain
- agregat `Invoice`
- entite `InvoiceLine`
- value object `InvoiceStatus`

### Application
- `SearchInvoicesUseCase`
- `GetInvoiceDetailUseCase`
- `InvoiceSummaryView`
- `InvoiceDetailView`
- `InvoiceLineView`

### Infrastructure
- persistance JPA `cm_invoices` et `cm_invoice_lines`
- adapter repository facture
- indexes sur numero, client, statut et date d'emission

### API
- `GET /api/invoices`
- `GET /api/invoices/{invoiceId}`

## Frontend

### Ecrans
- ecran liste des factures
- detail de facture dans le panneau lateral
- modale de creation manuelle de facture

### Composants
- tableau des factures
- panneau detail facture
- filtres par numero, client et date d'edition
- modale de creation manuelle
- actions de consultation et de creation
- template PDF facture sans logo pour le moment, avec en-tete societe / client, tableau des lignes et recapitulatif fiscal

### Appels API
- `GET /api/invoices`
- `GET /api/invoices/{invoiceId}`

### Navigation et comportements UI
- l'ecran est accessible depuis `Administration > Factures`
- la liste se charge automatiquement a l'ouverture
- le bouton `Creer une nouvelle facture` est dans la barre d'actions haute, alignee a gauche
- les filtres suivent le standard frontend avec bouton `Filtres` et bloc repliable
- le clic sur une ligne ouvre le detail dans le panneau lateral
- la creation manuelle ouvre une modale standard du projet
- la modale recharge la liste puis se referme apres creation
- les messages visibles sont affiches dans la barre d'actions, a droite des boutons generaux
- les erreurs visibles cote utilisateur sont explicites
- la recherche privilegie un chargement cible par numero, client ou date d'edition plutot qu'une liste exhaustive non filtree
- l'ouverture de l'ecran charge les `10` factures les plus recentes
- les resultats de recherche sont pagines avec `10` factures par page par defaut
- le nombre de factures par page est modifiable depuis les filtres
- les actions `Precedent` / `Suivant` ne s'affichent que si plusieurs pages existent
- si le backend desktop est indisponible, l'ecran remonte une erreur technique explicite et n'affiche aucune facture de demonstration

## Criteres d'acceptation

- l'utilisateur peut ouvrir l'ecran `Factures` depuis le menu `Fonctions`
- l'utilisateur peut filtrer les factures par numero, client et date d'edition
- l'utilisateur voit les `10` dernieres factures au chargement, puis peut paginer les resultats de recherche
- l'utilisateur peut consulter le detail complet d'une facture depuis la liste
- l'utilisateur peut creer une facture manuelle depuis une modale
- l'utilisateur peut renseigner les informations emetteur / destinataire et saisir plusieurs lignes avec HT / TVA / TTC
- l'utilisateur peut selectionner un produit pour pre-remplir automatiquement le libelle d'une ligne
- l'ecran compile et consomme l'API facture dediee
