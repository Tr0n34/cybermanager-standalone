# Feature ID: F-025

## Nom

Fusion par glisser-deposer des lignes produit identiques dans le detail de session

## Contexte

Dans le detail d'une session, un client peut accumuler plusieurs lignes produit strictement identiques. Cette repetition alourdit la lecture et complique la correction rapide par le personnel de comptoir.

## Acteurs

- Employe du cybercafe

## Objectif

Permettre de fusionner deux lignes produit strictement identiques par glisser-deposer depuis le detail d'une session, y compris quand ces lignes sont en dette.

## Bounded context

- session
- sales
- debt

## Regles metier

- seules deux lignes de type `PRODUCT` peuvent etre fusionnees
- les deux lignes doivent appartenir a la meme session et au meme client
- les deux lignes doivent partager le meme libelle, le meme montant unitaire, le meme etat de dette et la meme date de vente
- une ligne ne peut pas etre fusionnee avec elle-meme
- la fusion remplace les deux lignes d'origine par une seule ligne au montant cumule
- si les deux lignes etaient en dette, une seule dette ouverte remplace les deux dettes d'origine
- la fusion ne doit jamais s'appliquer aux abonnements ni aux lignes de connexion

## Backend

### Cas d'usage

- MergeSaleLines

### Application

- MergeSaleLinesUseCase

### API

- commande Tauri `merge_sale_lines`

## Frontend

### Ecrans

- ecran `Sessions`

### Comportements UI

- une ligne produit du detail de session peut etre glissee sur une autre ligne produit identique
- la ligne cible prend un etat visuel de drop quand la fusion est autorisee
- apres fusion, le detail de session est recharge et le message utilisateur confirme l'action
- si les lignes ne sont pas strictement compatibles, la fusion est refusee proprement

## Criteres d'acceptation

- deux lignes produit identiques peuvent etre fusionnees par glisser-deposer
- deux lignes produit identiques en dette peuvent etre fusionnees par glisser-deposer
- deux lignes non identiques ne peuvent pas etre fusionnees
- les lignes source disparaissent au profit d'une ligne cumulee
- les dettes ouvertes restent coherentes apres fusion
