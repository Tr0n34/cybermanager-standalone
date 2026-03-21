# AGENTS.md

## Contexte projet

CyberManager est une application desktop de gestion d'un cyber cafe.

Stack cible :
- Shell desktop / backend natif : Tauri 2
- Backend applicatif : Rust
- Build standard : Cargo + Tauri CLI + npm/pnpm pour Angular
- Orchestration workspace : Maven multi-module autorise si necessaire pour le mono-repo, mais non standard Tauri
- Architecture backend : DDD
- Frontend : Angular
- Communication frontend/backend : commandes Tauri, events Tauri, JSON
- Base de donnees : PostgreSQL
- Mapping : conversions Rust explicites (`From`, `Into`, `TryFrom`) ou fonctions de mapping dediees
- Tests backend : cargo test
- Tests frontend : Angular unit tests

## Objectifs

L'application permet de :
- gerer les utilisateurs et leurs roles
- gerer les produits, abonnements, clients et sessions
- suivre les ventes, dettes, vues de monitoring et historique

## Architecture backend attendue

Le backend Rust est organise selon les standards DDD :
- `domain`
- `application`
- `infrastructure`
- `tauri`

La couche `tauri` remplace l'ancienne couche `api` REST.

Exemple :

backend/
|- Cargo.toml
|- src/
|  |- domain/
|  |  |- users/
|  |  |- products/
|  |  |- subscriptions/
|  |  |- customers/
|  |  |- sales/
|  |  |- sessions/
|  |  |- monitoring/
|  |  `- reporting/
|  |- application/
|  |  |- commands/
|  |  |- queries/
|  |  |- views/
|  |  |- usecases/
|  |  `- services/
|  |- infrastructure/
|  |  |- persistence/
|  |  |- postgres/
|  |  |- repositories/
|  |  |- adapters/
|  |  `- configuration/
|  `- tauri/
|     |- commands/
|     |- dto/
|     |- mappers/
|     `- events/

Le frontend Angular reste separe dans `frontend/`.

## Regles DDD backend

### Convention de structuration backend

L'organisation Rust doit rester d'abord par couche technique, puis par bounded context a l'interieur de la couche.

Exemples attendus :
- `crate::domain::model::users`
- `crate::domain::port::users`
- `crate::application::commands::users`
- `crate::application::queries::users`
- `crate::application::views::users`
- `crate::application::usecases::users`
- `crate::application::services::users`
- `crate::infrastructure::adapters::persistence::users`
- `crate::infrastructure::repositories::persistence::users`
- `crate::infrastructure::postgres::users`
- `crate::tauri::commands::users`
- `crate::tauri::dto::users`
- `crate::tauri::mappers::users`

Regles :
- ne pas mettre le bounded context a la racine avant la couche
- le bounded context doit apparaitre a l'interieur du module de couche
- respecter la meme logique sur tous les contexts

### Domain

Contient exclusivement :
- entites metier
- value objects
- agregats
- ports entrants et sortants du domaine si necessaire
- evenements de domaine
- contrats de repository
- regles metier pures

Contraintes :
- aucune dependance Tauri
- aucune dependance SQL concrète
- aucune logique technique
- aucune exposition de commande Tauri
- aucune serialisation de transport imposee si elle n'est pas utile au domaine
- package / module racine attendu : `crate::domain::*`

### Application

Contient :
- use cases
- services applicatifs
- read models applicatifs
- orchestrations metier
- transactions applicatives si necessaire via abstraction

Contraintes :
- depend du domain, jamais de la couche Tauri
- ne contient pas de logique d'infrastructure concrète
- les use cases prennent en entree une `Command` ou une `Query`
- les use cases retournent une `View`, un resultat type ou une erreur applicative
- les use cases exposent une methode `execute`
- module racine attendu : `crate::application::*`

### Infrastructure

Contient :
- adapters de persistance
- acces PostgreSQL
- implementations concretes des repositories
- configuration technique
- clients externes
- mapping base de donnees

Contraintes :
- peut dependre de `application` et `domain`
- ne doit pas contenir la logique metier centrale
- pas d'appel SQL brut hors adapter / repository / gateway dedie
- module racine attendu : `crate::infrastructure::*`

### Tauri

Contient :
- commandes Tauri exposees au frontend
- DTO d'entree / sortie de transport
- mappers de transport
- emission d'evenements frontend si necessaire
- bootstrap Tauri
- wiring avec l'etat partage de l'application

Contraintes :
- une commande Tauri ne retourne jamais une entite de domaine brute si un DTO de transport est requis
- une commande Tauri appelle les use cases / services applicatifs
- pas d'acces direct a PostgreSQL depuis une commande Tauri
- pas de logique metier complexe dans les commandes
- module racine attendu : `crate::tauri::*`

## Communication frontend / backend

Le frontend Angular ne consomme plus une API REST locale Spring Boot.
Il appelle le backend natif via :
- commandes Tauri (`invoke`)
- events Tauri si necessaire
- payloads JSON fortement types

Regles :
- ne pas dupliquer une couche REST locale si elle n'est pas strictement necessaire
- toute interaction Angular -> backend passe par un service Angular dedie
- toute commande exposee cote Tauri doit avoir un DTO d'entree / sortie clair
- les erreurs techniques et metier doivent etre converties en erreurs de transport lisibles

## Persistance

Base cible :
- PostgreSQL

Technologies backend recommandees :
- `sqlx` ou `Diesel` pour l'acces base
- migrations versionnees
- repositories d'infrastructure qui implementent les contrats du domaine / de l'application

Regles :
- pas d'acces SQL depuis le frontend
- pas d'acces SQL direct depuis la couche `tauri`
- toute persistance doit etre encapsulee dans `infrastructure`

## Mapping

Le mapping ne repose plus sur MapStruct.

Regles :
- privilegier `From`, `Into`, `TryFrom`
- sinon utiliser des fonctions / modules de mapping explicites
- separer :
    - objets de domaine
    - objets applicatifs
    - DTO Tauri
    - modeles de persistance

Interdictions :
- ne pas melanger DTO Tauri, vues applicatives et objets de domaine
- ne pas exposer directement les modeles de persistance

## Architecture frontend attendue

Organisation Angular par feature.

frontend/src/app/
|- core/
|- shared/
|- layout/
`- features/
   |- auth/
   |- dashboard/
   |- users/
   `- reporting/

### core

Contient les services transverses, gardes, interceptors, adaptateurs Tauri et infrastructure Angular commune.

### shared

Contient :
- composants reutilisables
- pipes
- directives
- modeles partages

### features

Chaque feature contient :
- `pages`
- `components`
- `services`
- `models`
- `routes` si necessaire
- etat local si necessaire

### Structuration frontend attendue

Pour toute nouvelle page Angular de gestion ou de CRUD :
- la page principale vit dans `features/<feature>/pages`
- les sous-composants reutilisables vivent dans `features/<feature>/components`
- les appels au backend Tauri restent dans `features/<feature>/services`
- les interfaces et types restent dans `features/<feature>/models`
- les styles substantiels doivent vivre dans un fichier `*.component.css` dedie plutot que dans un gros bloc inline
- les listes CRUD doivent privilegier un schema stable :
    - barre d'actions haute avec bouton `Filtres` et action principale `Creer un nouvel ...`
    - bloc `filters-grid collapsible` avec animation legere d'ouverture / fermeture
    - champs de filtre compacts et alignes a gauche, sans largeur pleine si le contenu attendu est court
    - liste a gauche et panneau de creation / edition a droite si le flux s'y prete
    - pas de bouton `Nouveau` duplique dans la colonne de droite si l'action de creation principale est deja visible en haut
    - si un panneau secondaire sert seulement a de l'ajout ponctuel, expliciter s'il doit etre ferme par defaut

## Bounded contexts

### auth
Authentification et recuperation de l'utilisateur courant.

### users
Gestion des employes, administrateurs et roles applicatifs.

### product
Catalogue des produits vendus au cybercafe.

### subscription
Offres d'abonnement et credit de temps associe.

### customer
Gestion des clients occasionnels et abonnes.

### sales
Vente de produits, d'abonnements et de temps de connexion.

### session
Gestion des sessions de connexion sur les postes.

### monitoring
Vue operationnelle de la journee, agregee et lisible.

### reporting
Historique journalier et consultation des journees passees.

## Regles frontend

- architecture par feature
- composants simples et fortement types
- services Angular dedies aux appels backend
- pas de logique metier lourde dans les composants
- typage strict TypeScript
- toujours isoler les modeles d'entree/sortie
- encapsuler `invoke` et les abonnements aux events dans des services Angular
- pour les formulaires reactifs, ne pas attendre de reactivite d'un `computed` base directement sur `form.getRawValue()`
- preferer `signals`, `valueChanges` ou un state local explicite pour les filtres instantanes
- toute page de configuration doit normaliser les valeurs avant sauvegarde et rendre visible la confirmation d'enregistrement
- pour les ecrans CRUD frontend, normaliser les filtres dans un bloc `filters-grid collapsible` pilote par un bouton `Filtres` avec icone
- l'ouverture et la fermeture des filtres ou panneaux secondaires doivent etre fluides, rapides et discretes, jamais abruptes
- les champs de filtre doivent rester compacts, alignes a gauche et calibres selon leur contenu fonctionnel
- l'action principale `Creer un nouvel ...` ou `Creer une nouvelle ...` doit etre visible en haut de page a cote du bouton `Filtres`
- ne pas dupliquer un bouton `Nouveau` dans la colonne de droite si la creation principale existe deja dans l'entete
- lorsqu'un panneau secondaire sert seulement a de l'ajout ponctuel, il peut etre ferme par defaut pour reduire la charge visuelle
- toute modale frontend de calcul ou de simulation doit reproduire la logique metier backend de reference ou expliciter si elle n'est qu'indicative

## Workflow attendu pour l'agent

Pour toute nouvelle fonctionnalite :

1. lire la feature dans `documentations/features`
2. identifier le bounded context impacte
3. implementer le domain Rust
4. implementer l'application Rust
5. implementer l'infrastructure Rust
6. implementer les commandes Tauri et DTO de transport
7. implementer le frontend Angular de la feature
8. ecrire ou completer les tests backend et frontend
9. verifier le respect DDD
10. mettre a jour la documentation de feature si le comportement livre a evolue
11. resumer les fichiers modifies

## Regles de livraison

Une tache est terminee si :
- le code compile
- les tests pertinents passent
- les couches DDD sont respectees
- aucune commande Tauri n'expose directement un modele de persistance
- le frontend consomme correctement les commandes Tauri
- la documentation fonctionnelle est a jour quand le comportement utilisateur change
- un resume clair des changements est fourni

## Interdictions

- ne pas retourner de modele de persistance dans les commandes Tauri
- ne pas acceder a PostgreSQL depuis une commande Tauri
- ne pas mettre de logique metier complexe dans les adapters ou les commandes Tauri
- ne pas melanger DTO de transport, vues applicatives et objets domain
- ne pas creer de dependance circulaire entre modules
- ne pas reconstruire artificiellement une API REST locale Spring Boot si Tauri suffit

## Convention de reponse de l'agent

Quand une implementation est proposee, toujours fournir :
- les modules concernes
- les fichiers crees / modifies
- les choix d'architecture
- les points de vigilance

## Recommandations techniques

### Build et execution

Commandes usuelles :
- installation dependances frontend
- build Angular
- lancement Tauri en dev
- build Tauri pour packaging

Exemples :
- `npm install`
- `npm run build`
- `npm run tauri dev`
- `npm run tauri build`

### Structure standard du projet

Exemple :

/
|- frontend/
|  |- package.json
|  |- angular.json
|  `- src/
|- src-tauri/
|  |- Cargo.toml
|  |- tauri.conf.json
|  |- build.rs
|  `- src/
`- pom.xml

Le `pom.xml` racine peut servir d'orchestrateur si necessaire, mais la compilation effective Tauri repose sur Cargo et la CLI Tauri.