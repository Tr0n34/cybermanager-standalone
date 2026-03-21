# Feature ID: F-027

## Nom

Statistique d'occupation des postes.

## Contexte

Le cybercafe doit pouvoir mesurer le taux d'occupation de chaque poste sur une plage de dates, afin d'evaluer l'utilisation reelle du parc et de comparer cette occupation aux heures d'ouverture theoriques.

## Acteurs

- Administrateur
- Utilisateur

## Objectif

Fournir un ecran d'administration dedie qui affiche, pour chaque poste, le nombre d'heures occupees et le taux d'occupation sur une periode donnee, ainsi qu'un taux d'occupation total agrege.

## Bounded context

- reporting
- session
- product

## Regles metier

- l'ecran charge des statistiques sur une plage de dates configurable
- l'utilisateur saisit le `nombre d'heures d'ouverture par jour`
- pour un poste, le taux d'occupation est calcule comme `heures occupees / (heures d'ouverture par jour x nombre de jours)`
- le taux d'occupation total est calcule sur la capacite cumulee de tous les postes de la plage
- les postes sans session sur la plage doivent apparaitre avec une occupation nulle
- une session ne compte que sur la portion qui recouvre reellement la plage demandee

## Backend

### Cas d'usage
- UC-1 Rechercher les statistiques d'occupation par poste sur une plage de dates

### Domain
- port `SessionRepository`
- port `WorkstationRepository`
- enregistrements de session et de poste existants

### Application
- `SearchWorkstationOccupancyQuery`
- `SearchWorkstationOccupancyUseCase`
- `WorkstationOccupancyView`
- `WorkstationOccupancyItemView`

### Infrastructure
- acces PostgreSQL aux sessions sur une plage de dates
- lecture des postes existants pour inclure les postes sans occupation

### API
- commande Tauri `search_workstation_occupancy`

## Frontend

### Ecrans
- ecran `Statistique d'occupation`

### Composants
- barre d'actions avec bouton `Filtres`
- bloc `filters-grid collapsible`
- cartes de synthese
- tableau par poste

### Appels API
- commande Tauri `search_workstation_occupancy`

### Navigation et comportements UI
- l'ecran est accessible depuis `Administration > Occupation`
- la page charge automatiquement les statistiques a l'ouverture
- les filtres portent sur `date de debut`, `date de fin` et `heures d'ouverture par jour`
- tout changement de filtre recharge les statistiques
- le resultat affiche les heures occupees et le pourcentage d'occupation par poste
- un resume global affiche la plage, les heures d'ouverture et le taux d'occupation total
- les erreurs visibles cote utilisateur sont affichees clairement dans la page

## Criteres d'acceptation

- l'utilisateur peut ouvrir l'ecran `Statistique d'occupation` depuis l'administration
- l'utilisateur peut filtrer les statistiques par plage de dates
- l'utilisateur peut definir le nombre d'heures d'ouverture par jour
- la page affiche chaque poste avec ses heures occupees et son taux d'occupation
- la page affiche un taux d'occupation total agrege sur l'ensemble des postes
