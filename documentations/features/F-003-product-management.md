# Feature ID: F-003

## Nom

Gestion des produits vendus par le cybercafe

## Contexte

Le cybercafe vend des produits aux clients, par exemple des boissons, accessoires ou services complementaires.
L'application doit permettre de gerer ce catalogue afin de faciliter les ventes.

## Acteurs

- Administrateur
- Employe du cybercafe

## Objectif

Permettre la creation, la consultation, la modification, l'activation et la desactivation des produits vendus.

## Ameliorations integrees

- ajout du service applicatif catalogue couvrant recherche, detail, creation, modification et changements de statut
- exposition d'un endpoint de recherche avec filtres `term`, `status` et `category`
- ajout d'une page Angular de gestion du catalogue avec service API dedie
- conservation d'un modele de produit simple oriente vente : nom, prix, categorie, statut
- ajout d'un ecran dedie aux types de produits relies au catalogue
- rattachement obligatoire de chaque produit a un type de produit porteur de TVA
- maintien d'une categorie produit saisissable librement, sans liste fermee
- ajout de la suppression produit
- refonte de l'ecran en mode liste compacte
- filtres instantanes par nom, categorie et statut avec pagination et taille de page configurable
- normalisation recente de l'ecran CRUD avec bouton `Filtres`, panneau `filters-grid collapsible` anime et bouton principal `Creer un nouveau produit`
- suppression du bouton `Nouveau` du panneau de droite au profit d'une creation centralisee en haut de page
- la creation produit s'ouvre dans une modale dediee qui se ferme a l'enregistrement ou a l'annulation
- la modification produit s'ouvre dans une modale dediee calquee sur la creation
- alignement a gauche de la zone `Filtres` et du bouton de creation pour garder une barre d'actions compacte et stable
- positionnement des messages de succes et d'erreur a droite des boutons d'action generaux

## Bounded context

- product

## Regles metier

- un produit possede un nom
- un produit possede un prix de vente
- un produit peut etre actif ou inactif
- un produit est rattache a un type de produit
- le type de produit porte le taux de TVA reutilise par la facturation
- un produit inactif ne peut plus etre vendu
- l'historique des ventes doit rester coherent meme si le produit est modifie plus tard

## Backend

### Cas d'usage
- CreateProduct
- UpdateProduct
- CreateProductType
- UpdateProductType
- DeleteProductType
- SearchProductTypes
- GetProductTypeDetails
- ActivateProduct
- DeactivateProduct
- DeleteProduct
- SearchProducts
- GetProductDetails

### Domain
- Product
- ProductType
- ProductId
- ProductTypeId
- ProductStatus
- Money

### Application
- CreateProductUseCase
- UpdateProductUseCase
- ActivateProductUseCase
- DeactivateProductUseCase
- SearchProductsUseCase
- GetProductDetailsUseCase
- CreateProductTypeUseCase
- UpdateProductTypeUseCase
- DeleteProductTypeUseCase
- SearchProductTypesUseCase
- GetProductTypeDetailsUseCase
- ProductView

### Infrastructure
- ProductJpaEntity
- ProductJpaRepository
- ProductRepositoryAdapter

### API
- GET /api/products
- GET /api/products/{id}
- POST /api/products
- PUT /api/products/{id}
- DELETE /api/products/{id}
- PUT /api/products/{id}/activate
- PUT /api/products/{id}/deactivate

### Parametres et comportements API
- `GET /api/products` accepte `term`, `status` et `category`
- les lectures sont accessibles sans header d'authentification dans l'etat actuel
- les operations d'ecriture exigent un bearer token et retournent le produit mis a jour
- les erreurs metier exposees par les routes d'ecriture suivent un contrat stable exploitable par le frontend

## Frontend

### Ecrans
- liste des produits
- liste des types de produits
- detail produit
- detail type de produit
- creation produit
- creation type de produit
- edition produit
- edition type de produit
- navigation depuis le shell principal vers l'ecran catalogue

### Composants
- products-table
- product-form
- product-status-badge
- product-category-filter
- product-type-selector

### Navigation et comportements UI
- la liste se charge a l'ouverture de l'ecran
- les filtres nom, type de produit et statut filtrent la liste immediatement a chaque saisie
- la taille de page est configurable et la pagination reste dans l'ecran
- le tableau catalogue reste compact avec badges de statut visuellement plus lisibles
- le bouton "Creer un nouveau produit" reste visible en haut de page a cote du bouton `Filtres`
- le bloc `Filtres` et le bouton de creation restent alignes a gauche
- le panneau des filtres s'ouvre et se referme avec une animation legere coherente avec les autres CRUD frontend
- le clic sur une ligne ou une action d'edition ouvre une modale de modification
- le clic sur "Creer un nouveau produit" ouvre une modale de creation au-dessus du catalogue
- le clic sur `Types de produits` ouvre un ecran CRUD dedie dans la meme zone `Gestion des tarifs`
- la creation ou l'edition d'un produit impose le choix d'un type de produit
- l'ecran produit n'expose plus de champ `categorie` distinct ; le type de produit est la seule classification visible
- l'annulation dans la modale ferme la modale et laisse l'utilisateur sur le catalogue produits
- l'enregistrement dans la modale ferme la modale et recharge immediatement la liste dans un etat de filtres permettant de voir le nouveau produit
- apres modification, activation, desactivation ou suppression, la liste est rechargee
- les erreurs de chargement ou de sauvegarde sont visibles dans la barre d'actions, a droite des boutons generaux
- la page combine le tableau catalogue et des modales de creation / edition dans un meme flux utilisateur
- le badge de statut actif / inactif doit rester visuellement distinct et lisible
- les dates et heures visibles dans l'ecran suivent le format `JJ/MM/AAAA HH:mm`
- `Precedent` et `Suivant` n'apparaissent que si plusieurs pages existent

## Criteres d'acceptation

- un employe peut consulter le catalogue
- un administrateur peut creer et modifier un produit
- un administrateur peut creer, modifier et supprimer un type de produit
- un produit inactif n'apparait plus dans les ventes
- un produit ne peut pas etre enregistre sans type de produit
- la liste permet de filtrer les produits actifs et inactifs
- la creation produit est accessible depuis l'ecran liste sans navigation cassee
- un produit peut etre supprime depuis l'ecran d'edition
- la modification produit suit le meme standard modal que la creation
