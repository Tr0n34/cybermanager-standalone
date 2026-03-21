# Feature ID: F-014

## Nom

Synthese financiere operationnelle du suivi

## Contexte

L'ecran `Suivi` sert aussi de point de lecture financiere immediate. Les montants exposes doivent coller a la plage selectionnee et ne pas dependre du detail actuellement ouvert.

## Acteurs

- Employe du cybercafe
- Administrateur

## Objectif

Afficher une synthese financiere compacte de la plage active, avec un detail par client qui reste centre sur les sessions et les achats rattaches.

## Bounded context

- monitoring
- sales
- session
- customer

## Regles metier

- l'argent encaisse est la somme de tout ce qui a ete encaisse sur la plage affichee
- la dette creee est la somme des dettes creees sur la plage affichee
- les totaux du haut ne dependent jamais du detail actuellement selectionne
- le detail d'un client rappelle ses propres totaux sur la meme plage
- les achats visibles dans le detail sont regroupes sous la session concernee
- un commentaire de session doit etre visible dans le detail quand il existe
- le detail doit rester lisible meme avec de nombreuses sessions terminees, via un repli explicite des sessions closes

## Frontend

### Navigation et comportements UI

- les cartes `Argent encaisse` et `Dette creee` sont visibles au-dessus de la liste
- les cartes se recalculent quand la plage ou le filtre nom change
- le detail client reste masque tant qu'aucun client n'est clique
- le detail affiche ses sessions dans des cartes compactes avec commentaire et achats rattaches
- le detail client utilise un panneau lateral plus large pour afficher proprement sessions, commentaires et achats

## Criteres d'acceptation

- les montants du haut changent quand on modifie la plage de dates
- les montants du haut restent lisibles sans ouvrir de detail
- ouvrir un client affiche ses sessions, achats et commentaires sur la plage active
