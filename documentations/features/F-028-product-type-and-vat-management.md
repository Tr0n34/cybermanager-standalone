# Feature ID: F-028

## Nom

Gestion des types de produits et de la TVA facturee

## Contexte

La facturation doit appliquer une TVA qui depend du type de produit ou du service facture. Le cybercafe doit donc gerer explicitement des types de produits relies aux produits, tout en rendant la TVA modifiable sur les abonnements et les tarifs de connexion.

## Acteurs

- Administrateur

## Objectif

Permettre de creer des types de produits persistants, relies aux produits, et d'utiliser leurs taux de TVA dans les factures.

## Bounded context

- product
- sales
- subscription
- invoices

## Regles metier

- un type de produit possede un nom
- un type de produit possede une TVA associee
- les types de produits n'ont pas de catalogue par defaut livre cote application
- un produit est rattache a un type de produit
- la TVA des abonnements est editable et vaut `20%` par defaut
- la TVA des tarifs de connexion est editable et vaut `20%` par defaut
- la TVA n'est exploitee, pour le moment, que dans la facturation
- une facture calcule la TVA de chaque ligne a partir du prix HT, de la quantite et du taux de TVA de l'element facture

## Frontend

### Ecrans

- ecran `Types de produits` dans `Gestion des tarifs`
- ecran `Produits` enrichi avec selection du type de produit
- ecran `Abonnements` enrichi avec saisie de TVA
- ecran `Tarifs de connexion` enrichi avec saisie de TVA

### Navigation et comportements UI

- `Gestion des tarifs` expose `Produits`, `Types de produits`, `Abonnements` et `Tarifs de connexion`
- l'ecran `Types de produits` permet de creer, modifier et supprimer un type
- chaque type affiche `nom du type` et `TVA associee`
- l'ecran `Produits` impose la selection d'un type de produit
- l'ecran `Produits` n'expose plus de categorie distincte, le type de produit devient la classification visible du catalogue

## Facturation

### Comportement

- l'outil de facturation permet de selectionner des produits, des abonnements et des services de connexion
- la colonne TVA d'une ligne facturee represente le montant TVA calcule pour la quantite choisie
- la ligne conserve le taux de TVA applique au moment de la creation de la facture
- le detail facture affiche le montant TVA et le taux utilise sur chaque ligne

## Criteres d'acceptation

- un administrateur peut creer un type de produit sans donnee semee par defaut
- un produit ne peut etre cree sans type de produit
- un administrateur peut modifier la TVA d'un abonnement
- un administrateur peut modifier la TVA d'un tarif de connexion
- une facture manuelle peut contenir un produit, un abonnement ou un service de connexion
- la TVA facturee varie selon le type de produit ou le service selectionne
