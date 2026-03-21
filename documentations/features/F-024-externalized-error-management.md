# Feature ID: F-XXX

## Nom

Gestion des erreurs externalisees.

## Contexte

Le backend Tauri/Rust utilisait encore des `expect`, des `unwrap` et des panics implicites dans plusieurs repositories PostgreSQL et dans certains use cases. Ces erreurs provoquaient des crashs violents du shell desktop et rendaient les messages retournes au frontend peu lisibles.

Le projet doit centraliser les codes d'erreurs, rendre les messages externalisables et faire remonter proprement les erreurs depuis le domaine et l'infrastructure jusqu'au transport Tauri.

## Acteurs

- Administrateur
- Utilisateur

## Objectif

Permettre au backend de signaler toute erreur fonctionnelle ou technique sous forme structuree, stable et lisible, sans panic implicite sur les chemins runtime normaux.

## Bounded context

- auth
- users
- customer
- subscription
- product
- monitoring
- reporting
- sales
- session

## Regles metier

- toute erreur backend exploitable par le frontend doit porter un code stable
- toute erreur transport backend doit etre convertible en payload JSON lisible
- `config/errors.json` est la reference externalisee des messages et statuts par code
- un repository PostgreSQL ne doit pas utiliser `expect` ou `unwrap` sur les chemins runtime
- un use case qui appelle un repository retournant `Result` doit propager une `ApplicationError`
- une commande Tauri ne doit exposer ni panic ni erreur PostgreSQL brute
- le frontend ne doit pas inventer de donnees de demonstration si une commande desktop est indisponible
- lorsqu'une donnee requise n'existe pas, l'application doit afficher une erreur technique ou fonctionnelle explicite au lieu d'un fallback silencieux

## Backend

### Cas d'usage

- UC-1 charger le catalogue d'erreurs externalise au demarrage
- UC-2 convertir les erreurs de repository PostgreSQL en `DomainError`
- UC-3 convertir les erreurs de use case en `ApplicationError`
- UC-4 convertir les erreurs applicatives en `TransportErrorDto`
- UC-5 retourner un code et un message lisibles au frontend Angular

### Domain

- `DomainError`
- codes stables de validation, conflit, indisponibilite et infrastructure

### Application

- `ApplicationError`
- `error_catalog`
- use cases qui propagent `Result<_, ApplicationError>`

### Infrastructure

- loader `config/errors.json`
- mapping PostgreSQL vers `DomainError`
- chargement au demarrage via `main`

### API

- commandes Tauri qui retournent `Result<..., TransportErrorDto>`
- payload d'erreur JSON avec code, message et statut

## Frontend

### Ecrans

- ecrans Angular deja existants consommant les commandes Tauri

### Composants

- notifications d'erreur
- formulaires et listes consommant les erreurs transport

### Appels API

- `invoke` Tauri vers les commandes backend existantes

### Navigation et comportements UI

- l'UI doit recevoir un message stable et lisible quand une commande backend echoue
- un echec backend ne doit pas provoquer un crash silencieux du shell desktop
- les erreurs de validation et de ressource introuvable doivent pouvoir etre affichees telles quelles
- si Tauri est indisponible, les services Angular retournent une erreur technique structuree `DESKTOP_BACKEND_UNAVAILABLE`
- aucune feature Angular ne doit injecter de catalogue, session, client, produit, abonnement, facture ou session de demonstration pour masquer une indisponibilite technique

## Criteres d'acceptation

- `config/errors.json` est charge au demarrage
- chaque code d'erreur backend expose existe dans le catalogue externalise
- les repositories PostgreSQL critiques n'utilisent plus `expect` ou `unwrap` sur les chemins runtime
- les use cases concernes propagent des `ApplicationError`
- les commandes Tauri convertissent les erreurs en `TransportErrorDto`
- les services Angular desktop ne fabriquent plus de donnees de demonstration quand Tauri est indisponible
- `cargo check` passe
