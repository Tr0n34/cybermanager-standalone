# Feature ID: F-001

## Nom

Authentification des utilisateurs

## Contexte

CyberManager doit permettre a un utilisateur de se connecter de maniere securisee afin d'acceder aux fonctionnalites correspondant a son role.

## Acteurs

- Administrateur
- Utilisateur

## Objectif

Permettre l'authentification d'un utilisateur via identifiant / mot de passe et la recuperation de son profil applicatif avant l'acces au shell principal.

## Ameliorations integrees

- separation explicite du module `auth` par rapport au referentiel `users`
- exposition de commandes Tauri dediees : chargement de session, connexion et deconnexion
- gestion d'erreurs transport homogenes cote authentification
- redirection automatique vers la page Sessions apres authentification
- protection du shell applicatif par guard frontend

## Bounded context

- auth
- users

## Regles metier

- seul un utilisateur actif peut s'authentifier
- un utilisateur desactive ne peut pas ouvrir de session
- les roles applicatifs sont charges au moment de l'authentification
- une tentative d'authentification invalide retourne une erreur metier explicite
- un utilisateur non authentifie arrive d'abord sur l'ecran de login
- un utilisateur authentifie entre ensuite dans l'application sur la page Sessions
- aucun identifiant ni mot de passe par defaut ne doit etre pre-rempli dans le formulaire
- si le backend desktop est indisponible, l'ecran de login affiche une erreur technique explicite au lieu de simuler une session

## Backend

### Cas d'usage
- LoginUser
- LoadCurrentAuthState
- LogoutUser

### Domain
- AuthSession
- User
- UserId
- AppRole

### Application
- LoginUseCase
- GetAuthStateUseCase
- LogoutUseCase
- AuthSessionView

### Infrastructure
- Postgres auth repository
- persistance de l'etat d'authentification courant
- mapping des erreurs PostgreSQL et transport

### API
- commande Tauri `login`
- commande Tauri `get_auth_state`
- commande Tauri `logout`

### Contrats API attendus
- `login` recoit `username` et `password`, puis retourne la session courante et les roles applicatifs
- `get_auth_state` retourne la session courante connue par le backend desktop
- `logout` invalide la session courante et retourne l'etat deconnexion
- en cas d'echec metier, le backend retourne une erreur structuree avec `code`, `message` et `status`

## Frontend

### Ecrans
- page de connexion
- shell principal protege
- recuperation du profil courant apres login
- redirection automatique vers la page Sessions apres authentification
- redirection automatique vers la page de connexion en cas de deconnexion ou d'absence de session

### Composants
- login-form
- authentication-error-banner

### Appels API
- invoke `login`
- invoke `get_auth_state`
- invoke `logout`

### Navigation et comportements UI
- l'utilisateur non authentifie ne peut pas acceder aux ecrans proteges
- l'utilisateur authentifie ne doit plus rester sur l'ecran de login
- un message d'erreur lisible est affiche si l'authentification echoue
- l'utilisateur authentifie entre par defaut sur la page Sessions
- le shell principal ne doit jamais afficher le menu lateral a un utilisateur non authentifie
- l'etat de session est recharge au demarrage de l'application
- la deconnexion est accessible depuis le shell principal
- le formulaire de login est vide a l'ouverture, sans identifiants de demonstration
- aucune session locale de secours n'est creee cote frontend si Tauri n'est pas disponible

## Criteres d'acceptation

- un utilisateur valide obtient une session authentifiee et son profil
- un utilisateur invalide recoit une erreur d'authentification
- un utilisateur inactif ne peut pas se connecter
- le frontend redirige vers la page Sessions apres connexion
- `get_auth_state` restitue le meme utilisateur que celui authentifie par `login`
- un utilisateur non authentifie ne peut pas acceder aux routes du shell
