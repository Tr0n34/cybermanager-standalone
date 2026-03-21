# Feature ID: F-009

## Nom

Suivi operationnel des clients sur plage de dates

## Contexte

Le personnel doit suivre l'activite d'une journee reelle qui peut deborder apres minuit. L'ecran de suivi doit donc couvrir une plage metier, rester reactif a la saisie et afficher un detail exploitable uniquement quand un client est choisi.

## Acteurs

- Employe du cybercafe
- Administrateur

## Objectif

Afficher une vue operationnelle filtrable par nom et par plage de dates, avec totaux financiers sur la plage et detail par client regroupant sessions, achats rattaches et commentaires de session.

## Bounded context

- monitoring
- session
- sales
- customer
- subscription

## Regles metier

- le suivi ne se limite plus strictement au jour calendaire courant
- la plage par defaut couvre `date du jour` a `date du jour + 1`
- cette plage par defaut permet de voir la fin de nuit rattachee a la journee du comptoir
- un client doit apparaitre dans `Suivi` s'il a eu une session active ou encore active a un moment quelconque de la plage
- l'argent encaisse correspond a la somme de tout ce qui a ete encaisse sur la plage affichee
- la dette creee correspond a la somme des dettes creees sur la plage affichee
- le detail reste invisible tant qu'aucun client n'a ete selectionne
- le detail d'un client affiche les sessions de la plage, les achats rattaches a chaque session et les commentaires de session
- les sessions terminees peuvent etre repliees dans le detail afin de privilegier les sessions encore actives
- la recherche par nom doit filtrer automatiquement des la saisie
- tout changement de plage de dates doit recharger immediatement le suivi

## Backend

### Cas d'usage

- SearchMonitoringCustomers
- GetMonitoringCustomerDetail

### Donnees restituees

- la liste retourne `customerId`, `name`, `type`, `remainingMinutes`, `consumedMinutes`, `purchasesTotal`, `debtTotal`, `collectedTotal`, `state`
- la liste est calculee sur la plage `startDate` / `endDate`
- le detail retourne les sessions de la plage
- chaque session detaillee retourne `startedAt`, `stoppedAt`, `label`, `comment`
- chaque session detaillee retourne aussi les ventes rattachees a cette session

## Frontend

### Ecrans

- ecran `Suivi`

### Navigation et comportements UI

- le titre visible est `Suivi`
- la barre `Filtres / Rafraichir` est placee sous le titre principal et reste alignee a gauche
- le bloc de filtres contient `Client`, `Du`, `Au`
- le filtre `Client` est reactif a la saisie
- les filtres de date sont reactifs au changement
- les cartes `Argent encaisse` et `Dette creee` refletent toujours la plage visible
- la liste des clients reste visible meme sans detail selectionne
- le detail apparait seulement apres clic sur un client
- recliquer le meme client referme le detail
- le panneau detail est volontairement plus large que sur un simple panneau secondaire pour laisser de la place aux sessions et achats rattaches

## Criteres d'acceptation

- la page s'ouvre avec une plage `aujourd'hui -> demain`
- saisir un nom filtre la liste sans bouton de validation
- changer `Du` ou `Au` recharge immediatement la liste
- l'utilisateur voit `Argent encaisse` et `Dette creee` calcules sur la plage courante
- aucun panneau detail n'apparait tant qu'aucun client n'est clique
- le detail d'un client liste ses sessions de la plage, les achats sur chaque session et les commentaires
- les sessions terminees peuvent etre masquees ou affichees via un bouton `+ / -` dedie
