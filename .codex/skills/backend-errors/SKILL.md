---
name: backend-errors
description: Revoir et implementer la gestion d'erreurs backend de CyberManager quand un changement touche les erreurs de domaine, les use cases applicatifs, les repositories PostgreSQL, les commandes Tauri ou le catalogue d'erreurs externalise dans `config/errors.json`. Utiliser cette skill quand il faut remplacer des `expect` ou des panic, propager des erreurs metier ou techniques, ou aligner la conversion entre `DomainError`, `ApplicationError` et `TransportErrorDto`.
---

# Backend Errors

## Purpose

Encadrer la gestion d'erreurs backend de CyberManager de bout en bout.

Faire remonter des erreurs explicites depuis `domain`, `application` et `infrastructure` jusqu'a `tauri`, sans panic implicite ni fallback silencieux.

## When to use

Utiliser cette skill lorsque l'on demande de :

- remplacer des `expect`, `unwrap` ou `panic!` backend
- corriger le mapping des erreurs entre `DomainError`, `ApplicationError` et `TransportErrorDto`
- ajouter ou modifier des codes d'erreurs dans `config/errors.json`
- faire remonter une erreur PostgreSQL propre cote Tauri
- revoir la lisibilite des erreurs de boot ou d'execution backend
- verifier qu'une commande Tauri retourne une erreur transport lisible

## Target architecture

Le flux d'erreur attendu est :

- `domain` produit une `DomainError` pour les erreurs metier ou techniques abstraites
- `application` convertit en `ApplicationError`
- `infrastructure` mappe les erreurs PostgreSQL, lock et transaction en `DomainError`
- `tauri` convertit `ApplicationError` en `TransportErrorDto`
- `config/errors.json` externalise les messages et statuts par code

Fichiers typiquement concernes :

- `src-tauri/src/domain/error.rs`
- `src-tauri/src/application/error.rs`
- `src-tauri/src/application/error_catalog.rs`
- `src-tauri/src/infrastructure/configuration/error_catalog_loader.rs`
- `src-tauri/src/infrastructure/postgres/**/*.rs`
- `src-tauri/src/application/usecases/**/*.rs`
- `src-tauri/src/tauri/commands/**/*.rs`
- `config/errors.json`

## Folder rules

- garder les types d'erreur de domaine dans `src-tauri/src/domain`
- garder la conversion applicative et le catalogue dans `src-tauri/src/application`
- garder le mapping PostgreSQL concret dans `src-tauri/src/infrastructure/postgres`
- ne pas acceder a `config/errors.json` directement depuis `domain`
- ne pas introduire de logique SQL ou Tauri dans `application`
- garder le fichier runtime des erreurs dans `config/errors.json` et supporter aussi `src-tauri/config/errors.json` via le loader de configuration

## Checks

### Domain

- verifier qu'aucun use case ou repository ne depend d'un panic pour signaler une erreur fonctionnelle
- verifier que `DomainError` porte un code stable et un message utile
- verifier que les erreurs de validation metier naissent dans le domaine quand c'est pertinent

### Application

- verifier que chaque use case convertit les `Result<_, DomainError>` en `ApplicationError`
- verifier que les `Option` metier sont transformees en `not_found` explicite quand necessaire
- verifier qu'un use case retourne toujours `Result<..., ApplicationError>` si un acces repository peut echouer

### Infrastructure

- verifier que les erreurs PostgreSQL sont mappees avec un code stable comme `DATABASE_QUERY_ERROR`
- verifier que les erreurs de transaction, connexion et verrou ont chacune un contexte explicite
- verifier que les repositories n'utilisent plus `expect` sur les chemins runtime

### Tauri

- verifier que les commandes Tauri retournent `Result<..., TransportErrorDto>`
- verifier que le mapping transport se fait uniquement a partir d'une `ApplicationError`
- verifier qu'aucune commande ne laisse remonter une erreur brute de repository ou de base

### Error catalog

- verifier que `config/errors.json` contient chaque code utilise cote backend
- verifier que le catalogue est charge au demarrage avant l'usage des erreurs applicatives
- verifier que le statut HTTP-like et le message par defaut restent coherents avec le code

## Dependency rules

Respecter les dependances suivantes :

- `infrastructure` -> `domain::error::DomainError`
- `application` -> `domain::error::DomainError`
- `tauri` -> `application::error::ApplicationError`
- `main` -> charge `config/errors.json` via `infrastructure/configuration`

Interdits :

- `domain` depend du catalogue JSON
- `tauri` mappe directement une erreur PostgreSQL
- `infrastructure` retourne des `String` a la place d'une erreur structuree sur les chemins runtime
- reintroduire des `expect` sur les chemins d'execution normaux

## Review questions

1. L'erreur est-elle creee dans la bonne couche ?
2. Le code d'erreur est-il stable et present dans `config/errors.json` ?
3. Le use case convertit-il correctement `DomainError` en `ApplicationError` ?
4. La commande Tauri convertit-elle correctement `ApplicationError` en `TransportErrorDto` ?
5. Un `Option` métier absent est-il transforme en `not_found` explicite ?
6. Un acces PostgreSQL peut-il encore panic sur un chemin runtime normal ?
7. Le message de transport est-il lisible pour le frontend ?
8. Le fichier `config/errors.json` couvre-t-il les nouveaux codes ajoutes ?

## Migration rule

Quand un fichier backend contient encore un `expect` ou un `unwrap` runtime :

1. identifier si l'erreur doit vivre en `DomainError` ou seulement en `ApplicationError`
2. convertir le port/repository pour retourner `Result`
3. propager dans le use case avec `map_err(ApplicationError::from)?`
4. convertir dans la commande Tauri avec `map_err(to_transport_error_dto)`
5. ajouter ou mettre a jour le code dans `config/errors.json`
6. verifier `cargo check` puis le comportement Tauri concerne

## Output format

Quand cette skill est utilisee, fournir une sortie structuree avec :

- conformite globale : `OK` ou `KO`
- resume du flux d'erreur actuel
- codes d'erreurs ajoutes ou modifies
- fichiers concernes
- panic / `expect` encore presents
- correctifs recommandes
- points de vigilance sur `config/errors.json` et le boot

## Expected review style

Le verdict doit etre concret, actionnable et oriente propagation d'erreurs.

Exemples :

- `KO - le repository PostgreSQL sessions panic encore sur une erreur SQL au lieu de retourner DomainError`
- `KO - la commande Tauri reporting mappe directement une DomainError au lieu de passer par ApplicationError`
- `OK - les erreurs PostgreSQL, use cases et transport sont alignees et le catalogue externalise couvre tous les codes`
