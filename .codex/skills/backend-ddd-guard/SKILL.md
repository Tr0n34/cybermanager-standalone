---
name: backend-ddd-guard
description: Revoir et encadrer les changements backend Rust/Tauri de CyberManager avec une architecture DDD stricte. Utiliser cette skill quand un changement touche `src-tauri/src/domain`, `application`, `infrastructure` ou `tauri`, ou quand il faut verifier le placement des fichiers, les dependances de couches et les bounded contexts.
---

# Backend DDD Guard

## Purpose

Controler le respect de l'architecture DDD du backend CyberManager.

Verifier le decoupage par couches, le placement par bounded context, les dependances autorisees et l'usage correct des DTO, use cases, ports et adapters.

## When to use

Utiliser cette skill apres toute modification backend significative, en particulier si le changement touche :

- `src-tauri/src/domain`
- `src-tauri/src/application`
- `src-tauri/src/infrastructure`
- `src-tauri/src/tauri`

L'utiliser apres :

- ajout de fichiers Rust
- deplacement de fichiers
- creation de use cases
- ajout de commandes Tauri
- ajout de repositories ou adapters
- refactoring de bounded context

## Target architecture

Le backend est organise par couche technique, puis par bounded context.

Exemples attendus :

- `src-tauri/src/domain/model/users/...`
- `src-tauri/src/domain/port/users/...`
- `src-tauri/src/application/commands/users/...`
- `src-tauri/src/application/queries/users/...`
- `src-tauri/src/application/views/users/...`
- `src-tauri/src/application/usecases/users/...`
- `src-tauri/src/application/services/users/...`
- `src-tauri/src/infrastructure/repositories/users/...`
- `src-tauri/src/infrastructure/postgres/users/...`
- `src-tauri/src/infrastructure/adapters/users/...`
- `src-tauri/src/tauri/commands/users/...`
- `src-tauri/src/tauri/dto/users/...`
- `src-tauri/src/tauri/mappers/users/...`

Appliquer la meme logique a `auth`, `users`, `products`, `subscriptions`, `customers`, `sales`, `sessions`, `monitoring`, `reporting`, `company` et `invoices`.

## Folder rules

Un fichier metier appartenant a un bounded context ne doit pas etre place directement a la racine d'une couche.

Interdit :

- `domain/model/user.rs`
- `domain/port/user_repository.rs`
- `application/usecases/create_user.rs`
- `application/queries/list_products.rs`
- `infrastructure/repositories/user_repository_impl.rs`
- `tauri/commands/create_user.rs`

Attendu :

- `domain/model/users/user.rs`
- `domain/port/users/user_repository.rs`
- `application/usecases/users/create_user.rs`
- `application/queries/products/list_products.rs`
- `infrastructure/repositories/users/user_repository_impl.rs`
- `tauri/commands/users/create_user.rs`

Exceptions autorisees a la racine d'une couche :

- `mod.rs`
- bootstrap ou wiring
- composants transverses reels
- primitives partagees cross-context

## Checks

### Structure

- verifier que chaque fichier est dans la bonne couche
- verifier que chaque fichier est dans le bon bounded context
- verifier que les fichiers racine de couche sont seulement du glue code ou du partage transverse
- verifier qu'aucun fichier metier contextuel n'est a plat a la racine

### Tauri

- verifier qu'une commande Tauri appelle un use case applicatif
- verifier qu'une commande Tauri n'accede pas directement a PostgreSQL
- verifier que les DTO Tauri sont separes des objets metier
- verifier que les mappers Tauri convertissent correctement transport et application/domain
- verifier que les erreurs techniques sont converties cote transport

### Application

- verifier que les use cases exposent `execute`
- verifier que les use cases orchestrent sans logique technique parasite
- verifier que la couche application depend du domain
- verifier que la couche application ne depend ni de Tauri ni de PostgreSQL

### Domain

- verifier que le domain contient entites, value objects, aggregates et regles metier pures
- verifier que le domain ne depend ni de Tauri ni de l'infrastructure
- verifier que le domain ne contient pas de SQL
- verifier que le domain ne contient pas de DTO de transport

### Infrastructure

- verifier que l'infrastructure contient seulement les implementations techniques
- verifier que PostgreSQL reste dans l'infrastructure
- verifier que l'infrastructure n'orchestre pas le metier principal

## Dependency rules

Respecter les dependances suivantes :

- `tauri` -> `application`
- `application` -> `domain`
- `infrastructure` -> `domain`
- `infrastructure` -> `application`

Interdits :

- `domain` -> `application`
- `domain` -> `infrastructure`
- `domain` -> `tauri`
- `application` -> `tauri`
- `tauri` -> `infrastructure` en contournant l'application
- `tauri` ou `application` manipulent directement les modeles de persistance

## Review questions

1. Le fichier est-il dans la bonne couche ?
2. Le fichier est-il dans le bon bounded context ?
3. Un fichier racine de couche est-il vraiment transverse ?
4. La commande Tauri passe-t-elle par un use case ?
5. Le use case orchestre-t-il sans detail technique ?
6. Le domain porte-t-il bien la logique metier centrale ?
7. L'infrastructure reste-t-elle purement technique ?
8. Les DTO transport sont-ils separes du modele metier ?
9. Les dependances entre couches respectent-elles la direction prevue ?
10. Un fichier a plat doit-il etre deplace dans un dossier contextuel ?

## Migration rule

Si un fichier a plat appartient clairement a un bounded context, le deplacer dans le sous-dossier adequat et mettre a jour les `mod.rs`.

Exemples :

- `application/usecases/create_user.rs` -> `application/usecases/users/create_user.rs`
- `tauri/dto/product_dto.rs` -> `tauri/dto/products/product_dto.rs`
- `domain/model/subscription.rs` -> `domain/model/subscriptions/subscription.rs`

## Output format

Toujours fournir une sortie structuree avec :

- conformite globale : `OK` ou `KO`
- resume de l'etat architectural
- violations detectees
- fichiers concernes
- regle violee
- correctifs recommandes
- deplacements de fichiers a effectuer

## Expected review style

Le verdict doit etre concret, actionnable et oriente correction.

Exemples :

- `KO - la commande Tauri users/create_user appelle directement un repository d'infrastructure`
- `KO - le fichier application/usecases/create_user.rs doit etre deplace vers application/usecases/users/create_user.rs`
- `OK - la separation tauri / application / domain est respectee sur le bounded context users`
