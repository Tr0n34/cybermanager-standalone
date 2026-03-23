# Feature ID: F-007

## Nom

Gestion du temps de connexion

## Contexte

Le cybercafe doit suivre le temps de connexion utilise par les clients journaliers et par les abonnes avec une interface fluide, orientee comptoir, sans liste exhaustive inefficace.

## Acteurs

- Employe du cybercafe

## Objectif

Permettre de demarrer, suivre, convertir et terminer une session de connexion, avec creation d'un client journalier, creation d'un client abonne et recherche par autocompletion.

## Bounded context

- session
- customer
- subscription
- sales
- debt

## Regles metier

- une session possede une heure de debut
- une session peut posseder une heure de fin
- une session est liee a un client
- un client journalier peut etre cree directement dans l'ecran sessions
- un client abonne peut etre cree directement dans l'ecran sessions
- un client abonne existant doit etre retrouvable par autocompletion
- l'autocompletion de `Demarrer une session` doit s'appuyer sur les donnees reelles disponibles, y compris les sessions avec credit actif, et pas uniquement sur un referentiel client optionnel
- un abonne actif avec du credit doit pouvoir demarrer et terminer une session
- un abonne sans credit disponible ne peut pas demarrer une nouvelle session
- un abonne deja present dans `Sessions en cours` ne peut pas etre lance une seconde fois tant que sa session n'est pas terminee
- un client journalier en session peut etre converti en abonne sans quitter l'ecran sessions
- le calcul de connexion et du montant a payer ne depend jamais du type client, uniquement du credit temps present ou absent sur la session
- un abonnement ajoute a un client recharge son credit temps et ce credit doit etre pris en compte immediatement par les calculs de session
- deux clients de passage peuvent partager un meme prenom ; le nom seul n'est donc pas un identifiant metier fiable pour distinguer deux personnes
- l'affichage des sessions du jour doit etre centre sur le nom du client
- la gestion des postes n'est pas exposee dans l'interface utilisateur
- la vue de detail d'une session doit afficher les achats du jour, le resume abonnement et les dettes ouvertes du client
- une session peut etre rattachee a un poste et ce rattachement reste modifiable depuis la ligne de session
- l'arret d'une session client journalier facturee et non reglee cree une dette ouverte
- les abonnements d'un client abonne sont cumulables
- l'arret d'une session doit restituer immediatement le total a payer pour cette session
- une session en cours peut etre mise en pause puis reprise sans quitter la liste des sessions en cours
- le detail d'une session peut declencher une vente produit ou une vente d'abonnement en modale
- le detail `A payer` inclut uniquement la connexion et les achats de la session non mis en dette
- les dettes ouvertes ne s'ajoutent pas au `A payer` immediat de la session en cours
- mettre un abonnement en dette retire son prix du `A payer` immediat mais conserve le credit temps accorde a la session
- supprimer une ligne d'abonnement retire aussi le credit correspondant et doit refaire apparaitre la part de connexion si elle redevient facturable
- la modale d'arret distingue ce qui est encaisse maintenant des dettes deja ouvertes
- la fiche client complete doit etre consultable directement depuis le nom du client dans l'ecran sessions, via une modale
- chaque session peut porter un commentaire libre
- le commentaire de session est enregistre automatiquement a la sortie de la zone de saisie et reste disponible apres rechargement, car il est persiste en base sur la session

## Backend

### Cas d'usage
- StartSession
- StopSession
- GetCurrentSession
- SearchSessionsOfDay
- DeductSubscriberTime
- CreateCustomer
- ConvertCustomerToSubscriber

### Domain
- Session
- SessionId
- SessionStartTime
- SessionEndTime
- ConsumedDuration
- RemainingSubscriptionTime

### Application
- StartSessionUseCase
- StopSessionUseCase
- SearchSessionsOfDayUseCase
- SessionView
- CurrentSessionsView

### Infrastructure
- SessionJpaEntity
- SessionJpaRepository
- SessionRepositoryAdapter

### API
- GET /api/sessions/day
- GET /api/sessions/current
- POST /api/sessions/start
- POST /api/sessions/{id}/pause
- POST /api/sessions/{id}/resume
- POST /api/sessions/{id}/stop
- POST /api/customers
- POST /api/customers/{id}/convert-to-subscriber

## Frontend

### Ecrans
- creation d'un client journalier et demarrage de session
- creation d'un client abonne et demarrage de session
- recherche autocompletion d'un abonne existant
- vue des sessions en cours
- vue des sessions du jour
- conversion d'un client journalier actif en abonne
- detail developpable par session en cours
- detail developpable par session du jour

### Composants
- walk-in-session-form
- subscriber-autocomplete
- new-subscriber-form
- active-sessions-table
- daily-sessions-table
- convert-to-subscriber-form

### Navigation et comportements UI
- l'ecran permet de saisir directement le nom d'un client journalier
- l'ecran permet de creer un client abonne avec son abonnement initial
- la recherche d'abonne se fait par autocompletion et non par liste exhaustive
- la recherche `Demarrer une session` ouvre une liste de suggestions visible sous le champ des le focus, au clic et a la saisie
- l'autocompletion d'abonne continue d'afficher les resultats de recherche meme si l'un d'eux a deja une session en cours
- toutes les zones de recherche possedent un label explicite
- les sessions en cours et du jour sont separees visuellement, les sessions du jour etant affichees dans un encart dedie en bas
- les sessions en cours et du jour affichent le nom du client et son type
- les sessions en cours affichent aussi l'email et le telephone du client a cote du type si ces informations existent, sans agrandir la ligne
- les sessions en cours affichent aussi le poste courant dans une colonne dediee apres `A payer`
- la zone `Sessions en cours` garde une hauteur stable, meme quand peu de lignes sont affichees
- la conversion d'un journalier en abonne est declenchable depuis une session en cours
- un bouton `Detail` ouvre sous la session le detail des achats du jour, l'abonnement et les dettes
- la vente produit pour une session en cours se declenche depuis la colonne de gauche sans quitter l'ecran
- la vente produit depuis session permet aussi de cocher la creation d'une dette
- le tableau des achats du detail session doit rester tres compact pour supporter de nombreuses lignes
- chaque ligne d'achat du detail session garde la meme hauteur visuelle qu'il y ait une seule ligne ou une liste plus longue
- les achats du jour et les dettes creees le jour meme sont affiches dans une chronologie unique
- une dette issue d'une vente apparait sur la meme ligne que la vente correspondante, avec une icone rouge de non-paiement
- les lignes en dette de meme nature peuvent etre regroupees visuellement avec une quantite cumulee
- le resume du detail signale seulement la presence de dettes par une icone a droite
- cliquer sur le nom d'un client dans `Sessions en cours` ouvre une modale de fiche client avec abonnement, credit, achats et dettes
- dans cette modale client, seuls les `10` derniers achats sont affiches initialement, avec chargement progressif par paquets de `10`
- les dates et heures visibles dans la session suivent le format `JJ/MM/AAAA HH:mm`
- l'arret d'une session affiche immediatement le total a payer calcule pour cette session
- chaque ligne de session en cours propose une action `Pause` ou `Reprendre` sans sortir la session de la liste
- le resume abonnement rappelle que les abonnements se cumulent
- l'interface privilegie des formulaires courts, compacts et des actions immediates pour un usage comptoir
- les colonnes et tableaux sont compactes et scrollables pour supporter un grand nombre de sessions
- les sessions en cours sont affichees sans pagination fonctionnelle cote ecran et utilisent toute la hauteur disponible avant scroll interne
- les formulaires `Client`, `Abonne existant` et `Nouvel abonne` restent legerement en retrait dans leur cadre, sans champs colles aux bordures
- les boutons `Demarrer la session` et `Creer et demarrer` sont centres dans le cadre de gauche
- la zone `Commentaire` du detail de session s'enregistre automatiquement au blur sans bouton de validation dedie
- cliquer n'importe ou sur la ligne de session hors controles interactifs doit ouvrir ou fermer le detail, y compris en fin de ligne apres la colonne `Poste`

## Criteres d'acceptation

- un client journalier peut etre cree et demarre depuis l'ecran sessions
- un client abonne peut etre cree et demarre depuis l'ecran sessions
- un abonne existant peut etre retrouve par autocompletion et demarrer une session
- un client avec credit encore disponible doit aussi pouvoir etre retrouve dans `Demarrer une session` meme si aucune fiche `Clients` n'existe encore
- un abonne deja present dans `Sessions en cours` ne peut pas etre relance et un message d'erreur explicite est affiche
- les sessions du jour affichent les noms des clients
- un client journalier actif peut etre converti en abonne depuis l'ecran sessions
- le detail d'une session affiche les dettes ouvertes du client en rouge
- le detail des achats reste lisible sans occuper excessivement de hauteur
- l'utilisateur voit le montant total a payer apres l'arret d'une session
- le detail est disponible aussi pour les sessions du jour
- un commentaire saisi sur une session reste visible apres navigation ou rechargement
- un client qui recoit du credit via un abonnement n'est facture en connexion que sur le depassement reel au-dela de ce credit
- un abonnement passe en dette ne doit plus etre encaisse dans `A payer`, mais son credit reste bien actif sur la session
- les operations comptoir avancees sont detaillees dans `F-016-session-counter-operations.md`
