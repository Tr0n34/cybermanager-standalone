---
name: frontend-modale
description: Revoir et implementer les modales frontend de CyberManager quand un changement touche un flux de creation, d'ajout ou de confirmation dans `frontend/src/app/features`. Utiliser cette skill quand il faut deplacer une creation hors d'un panneau lateral, standardiser une modale Angular de CRUD, ou garantir qu'une creation se ferme proprement a l'annulation et a la sauvegarde en rechargeant la liste.
---

# Frontend Modale

## Purpose

Encadrer les modales frontend des flux de creation et d'ajout dans CyberManager.

Garder une convention lisible entre modales et panneaux lateraux : selon l'ecran, reserver les modales aux creations ou ajouts ponctuels, ou utiliser aussi une modale de modification quand cela simplifie l'UI.

## When to use

Utiliser cette skill lorsque l'on demande de :

- transformer une creation inline en modale
- transformer une creation dans un panneau lateral en modale
- ajouter une modale de creation ou d'ajout a un CRUD Angular
- verifier la fermeture sur `Annuler` et `Enregistrer`
- garantir qu'un element cree reapparait directement dans la liste
- aligner un ecran CRUD avec les regles modales de `F-019`

## Target architecture

Les modales restent dans la feature concernee :

- `frontend/src/app/features/<feature>/pages`
- `frontend/src/app/features/<feature>/components`

Schema attendu :

- bouton principal de creation dans la barre d'actions haute
- ouverture d'une modale locale a la feature
- fermeture sur clic `Annuler` et apres sauvegarde reussie
- rechargement immediate de la liste apres creation
- edition dans un panneau lateral ou dans une modale selon la convention retenue par l'ecran

## Folder rules

- garder le state d'ouverture de modale dans la page de feature ou un composant local
- ne pas sortir une modale metier dans `shared` si elle n'est pas transverse
- garder les styles de modale dans le `*.component.css` de la feature concernee
- garder la sauvegarde dans le service Angular de la feature
- mettre a jour la feature doc quand le flux visible change

## Checks

### Workflow

- verifier que le bouton de creation ouvre bien une modale
- verifier que `Annuler` ferme la modale sans navigation parasite
- verifier que `Enregistrer` ferme la modale apres succes
- verifier que la liste est rechargee apres creation
- verifier que le nouvel element reste visible dans la liste apres creation
- verifier que le passage en modale supprime l'ancien cadre ou panneau de creation devenu redondant

### Layout

- verifier que la modale n'entre pas en conflit avec un eventuel panneau lateral d'edition
- verifier que le fond et le backdrop restent lisibles
- verifier que les actions principales de la modale restent claires et compactes
- verifier que le formulaire modal utilise un layout deux colonnes desktop `label / champ`
- verifier que les `input`, `select` et controles de la modale reutilisent bien le style standard du projet
- verifier qu'un stepper `- / +` n'est pas ajoute inutilement quand une simple saisie numerique suffit
- verifier qu'une modale CRUD n'affiche pas de bouton `Annuler` duplique en haut et en bas quand l'action basse suffit
- verifier que le layout modal repasse en une colonne sur mobile

### Architecture

- verifier que la page n'appelle pas Tauri directement
- verifier qu'un meme formulaire n'est pas duplique inutilement entre creation et edition si une reutilisation simple suffit
- verifier que l'edition respecte la convention de l'ecran : panneau lateral ou modale dediee
- verifier que la feature doc de l'ecran reference bien la modale

## Dependency rules

Respecter les dependances suivantes :

- `pages` -> `services` pour la sauvegarde
- `pages` -> `models` pour les payloads et vues
- `components` -> `models` si la modale est extraite

Interdits :

- creation principale encore inline dans la liste pour un CRUD standardise
- panneau lateral qui continue a servir a la fois la creation et l'edition alors que la convention impose une modale
- ancien cadre de creation conserve a droite alors que la creation passe deja par modale
- fermeture de modale qui laisse un state incoherent
- creation reussie qui ne recharge pas la liste
- duplication inutile d'une action `Annuler` dans l'en-tete et le footer de la modale

## Review questions

1. Le bouton principal ouvre-t-il bien une modale ?
2. `Annuler` ferme-t-il proprement la modale ?
3. `Enregistrer` recharge-t-il la liste puis ferme-t-il la modale ?
4. Le nouvel element reste-t-il visible apres creation ?
5. L'edition respecte-t-elle la convention de l'ecran : panneau lateral ou modale ?
6. Le service Angular reste-t-il l'unique point d'appel backend ?
7. Le formulaire est-il reutilise proprement sans duplication excessive ?
8. La modale evite-t-elle les boutons `Annuler` redondants ?
9. La feature doc est-elle a jour ?

## Migration rule

Si un ecran CRUD utilise encore un panneau ou un formulaire inline pour la creation :

1. introduire un state d'ouverture de modale dans la page
2. brancher le bouton principal de creation sur cette modale
3. fermer explicitement la modale sur `Annuler`
4. apres sauvegarde, recharger la liste puis fermer la modale
5. reserver le panneau lateral a l'edition / detail si l'ecran en a un, ou introduire une modale d'edition si l'ecran suit ce standard
6. mettre a jour la feature metier concernee et `F-019` si besoin

## Output format

Quand cette skill est utilisee, fournir une sortie structuree avec :

- conformite globale : `OK` ou `KO`
- resume du flux de creation
- ecrans concernes
- ecarts detectes
- correctifs recommandes
- impacts doc a mettre a jour

## Expected review style

Le verdict doit etre concret, actionnable et oriente flux utilisateur.

Exemples :

- `KO - la creation d'une offre d'abonnement ouvre encore le panneau lateral au lieu d'une modale`
- `KO - la modale client ne recharge pas la liste apres sauvegarde`
- `OK - la creation produit passe par une modale, l'edition suit la meme convention de l'ecran et la liste est rechargee apres enregistrement`
