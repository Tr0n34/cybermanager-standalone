# Feature ID: F-026

## Nom

Gestion des postes et affectation aux sessions

## Contexte

Le cybercafe doit pouvoir administrer ses postes et rattacher chaque session a un poste concret, modifiable en cours de vie de la session.

## Acteurs

- Employe du cybercafe
- Administrateur

## Objectif

Permettre de creer et modifier les postes depuis l'administration, puis d'affecter un poste a une session avec une saisie guidee par liste de postes existants.

## Bounded context

- workstation
- session

## Regles metier

- un poste possede un nom unique
- la gestion des postes permet la creation et la modification
- la liste des postes se filtre par nom
- la liste des postes permet de choisir le nombre de postes affiches par page
- la pagination `Precedent / Suivant` n'apparait que si plusieurs pages existent
- la creation et la modification se font en modale
- la sortie de modale recharge immediatement la liste des postes
- une session peut etre rattachee a zero ou un poste
- le poste d'une session peut etre modifie a tout moment
- la saisie du poste dans `Sessions` doit proposer les postes existants et n'enregistrer qu'un poste reellement connu

## Backend

### Cas d'usage

- SearchWorkstations
- GetWorkstationDetails
- CreateWorkstation
- UpdateWorkstation
- UpdateSessionWorkstation

### Donnees restituees

- un poste retourne `id`, `name`
- une session retourne aussi `workstationId`, `workstationName`

## Frontend

### Ecrans

- ecran `Postes` dans `Administration`
- ecran `Sessions`

### Navigation et comportements UI

- `Postes` suit le standard projet : bouton `Filtres`, action principale visible, recherche reactive, modales CRUD, pagination compacte
- la liste `Postes` reste volontairement compacte en largeur
- les lignes de la liste `Postes` restent denses pour afficher rapidement davantage de postes
- dans `Sessions`, une colonne `Poste` apparait apres `A payer`
- la colonne `Poste` permet une saisie texte avec liste de suggestions des postes existants
- sortir du champ enregistre l'affectation si le poste existe
- vider le champ retire l'affectation du poste

## Criteres d'acceptation

- un poste peut etre cree en base depuis l'ecran `Postes`
- un poste peut etre modifie en base depuis l'ecran `Postes`
- la liste se filtre automatiquement par nom
- la pagination apparait seulement si necessaire
- une session peut recevoir ou changer un poste depuis sa ligne
- l'affectation du poste est persistante et visible apres rechargement
