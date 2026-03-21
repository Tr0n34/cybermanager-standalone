---
name: frontend-filtre
description: Revoir et implementer les filtres frontend de CyberManager quand un changement touche un ecran Angular de liste ou de CRUD dans `frontend/src/app/features`. Utiliser cette skill quand il faut aligner un bouton `Filtres`, un bloc `filters-grid collapsible`, une barre d'actions alignee a gauche, ou garantir qu'une recherche textuelle filtre automatiquement les listes a la saisie.
---

# Frontend Filtre

## Purpose

Encadrer les filtres frontend des ecrans Angular de CyberManager.

Garantir une recherche immediate, lisible et coherente entre les CRUD, sans navigation parasite ni logique dupliquee.

## When to use

Utiliser cette skill lorsque l'on demande de :

- ajouter ou corriger un bouton `Filtres`
- ajouter un bloc `filters-grid collapsible`
- rendre une recherche reactive a la saisie
- aligner la barre `Filtres` et actions a gauche
- verifier qu'un filtre textuel trouve bien les elements attendus dans une liste
- corriger une autocompletion ou une liste de suggestions operationnelle
- revoir la coherence d'un ecran CRUD avec `F-019`

## Target architecture

Les filtres frontend vivent dans la feature concernee :

- `frontend/src/app/features/<feature>/pages`
- `frontend/src/app/features/<feature>/components`
- `frontend/src/app/features/<feature>/services`
- `frontend/src/app/features/<feature>/models`

Schema attendu :

- bouton `Filtres` dans la barre d'actions haute
- bloc `filters-grid collapsible` anime
- champs de filtre compacts et alignes a gauche
- recherche textuelle immediate sur `(input)` ou sur un state explicite equivalent
- quand un champ d'autocompletion est attendu, utiliser une liste de suggestions visible et pilotee par Angular plutot qu'un simple `datalist` si le shell desktop ne garantit pas un comportement fiable
- appels backend encapsules dans le service Angular de la feature

## Folder rules

- garder le state des filtres dans la page de feature ou un composant local a cette feature
- ne pas deplacer un filtre metier dans `shared` s'il n'est pas transverse
- garder la logique d'appel backend dans `services`
- garder les types de filtre et de liste dans `models`
- mettre a jour la feature fonctionnelle si le comportement visible change

## Checks

### UI

- verifier que la barre d'actions haute est alignee a gauche
- verifier que, pour les pages de consultation ou de reporting, la barre d'actions et les filtres sont places sous le titre principal et restent alignes a gauche
- verifier que `Filtres` reste visible a cote des actions principales
- verifier que l'ouverture / fermeture du bloc filtres est fluide
- verifier que les champs restent compacts et calibres selon leur contenu
- verifier que les messages d'etat visibles sont places a droite des boutons d'action generaux, dans la meme barre d'actions, sans deplacer le contenu principal
- verifier que les vues operationnelles par periode initialisent une plage de dates metier pertinente par defaut quand le domaine l'exige
- verifier qu'une suggestion de recherche operationnelle est alimentee par la source de verite la plus utile au flux reel, et non uniquement par un referentiel secondaire qui peut etre vide

### Filtering behavior

- verifier qu'une recherche textuelle filtre la liste a la saisie
- verifier que les champs date relancent eux aussi immediatement la lecture filtree quand ils changent
- verifier que le filtre trouve au minimum les champs fonctionnels attendus, notamment le nom quand il existe
- verifier qu'une autocompletion ouvre effectivement une liste visible au focus, au clic ou a la saisie quand le flux metier attend une decouverte guidee
- verifier que le changement d'un select relance aussi le filtrage
- verifier qu'un filtre actif n'impose pas de navigation ou de rechargement de page

### Feature wiring

- verifier que la page n'appelle pas Tauri directement
- verifier que les filtres passent par un service Angular dedie si une lecture backend est necessaire
- verifier que le fallback local reproduit aussi le filtrage attendu quand il existe
- verifier que la feature doc reference bien la recherche immediate et la barre d'actions alignee a gauche

## Dependency rules

Respecter les dependances suivantes :

- `pages` -> `services` pour la lecture filtree
- `pages` -> `models` pour les types de filtre
- `components` -> `models` seulement si un composant filtre est extrait

Interdits :

- appel `invoke` direct depuis une page ou un composant
- logique de filtre metier dupliquee entre plusieurs features sans raison
- barre d'actions principalement alignee a droite sur les CRUD standardises
- recherche textuelle qui attend un submit quand une recherche immediate est attendue
- autocompletion qui depend d'un jeu de donnees secondaire vide alors qu'une autre source metier disponible permettrait de proposer des resultats

## Review questions

1. Le bouton `Filtres` est-il present et bien place ?
2. La barre d'actions est-elle alignee a gauche ?
3. Le bloc `filters-grid` s'ouvre-t-il et se referme-t-il proprement ?
4. La recherche textuelle trouve-t-elle bien les elements par nom quand le domaine en a un ?
5. L'autocompletion affiche-t-elle une liste visible et utile quand le flux le demande ?
6. Les filtres select relancent-ils aussi la liste ?
7. Les appels backend passent-ils bien par le service Angular de la feature ?
8. Le fallback local reproduit-il le meme comportement de filtre ?
9. La feature doc de l'ecran est-elle a jour ?

## Migration rule

Si un ecran CRUD ne respecte pas le standard filtres :

1. ajouter ou corriger la barre d'actions haute alignee a gauche
2. ajouter ou corriger le bouton `Filtres`
3. convertir les champs de filtre dans un bloc `filters-grid collapsible`
4. brancher la recherche textuelle sur un filtrage immediat
5. si le domaine attend une autocompletion, verifier la source reelle des suggestions et utiliser une liste visible fiable dans le shell desktop
6. verifier le service Angular et son fallback
7. mettre a jour `F-019` ou la feature metier concernee si le comportement utilisateur change

## Output format

Quand cette skill est utilisee, fournir une sortie structuree avec :

- conformite globale : `OK` ou `KO`
- resume du comportement de filtre
- ecrans concernes
- ecarts detectes
- correctifs recommandes
- impacts doc a mettre a jour

## Expected review style

Le verdict doit etre concret, actionnable et oriente UX CRUD.

Exemples :

- `KO - la recherche client attend un submit alors que le projet impose un filtrage immediat a la saisie`
- `KO - la barre d'actions produits reste alignee a droite au lieu de garder `Filtres` et creation a gauche`
- `OK - la feature users suit le schema bouton Filtres, recherche immediate et barre d'actions alignee a gauche`
