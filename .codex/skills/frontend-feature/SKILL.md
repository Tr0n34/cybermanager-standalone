---
name: frontend-feature
description: Revoir et encadrer les changements Angular de CyberManager par feature. Utiliser cette skill quand un changement touche `frontend/src/app/core`, `shared`, `layout` ou `features`, ou quand il faut verifier l'architecture par feature, les services Tauri, les modeles et les conventions UI/CRUD du projet.
---

# Frontend Feature

## Purpose

Controler la qualite d'implementation des fonctionnalites Angular de CyberManager.

Verifier l'architecture par feature, la separation entre pages, composants, services et modeles, ainsi que les conventions UX/UI et Tauri du projet.

## When to use

Utiliser cette skill apres toute modification frontend significative, en particulier si le changement touche :

- `frontend/src/app/core`
- `frontend/src/app/shared`
- `frontend/src/app/layout`
- `frontend/src/app/features`

L'utiliser apres :

- ajout d'une feature
- ajout d'une page
- ajout d'un composant Angular
- ajout ou modification d'un service
- ajout d'un formulaire
- ajout d'une table ou zone de detail
- ajout de filtres
- modification de routing
- refactoring de feature

## Target architecture

Le frontend est organise par responsabilites globales et par features metier.

Arborescence attendue :

- `frontend/src/app/core`
- `frontend/src/app/shared`
- `frontend/src/app/layout`
- `frontend/src/app/features`

Chaque feature doit contenir, si pertinent :

- `pages`
- `components`
- `services`
- `models`
- `routes`

## Folder rules

Un composant, service, modele ou ecran appartenant a une feature ne doit pas etre place hors de cette feature sauf s'il est reellement transverse.

Interdit :

- composant metier de produits dans `shared`
- service de feature directement dans `core`
- modele de feature dans un dossier global sans justification

Attendu :

- tout ce qui appartient a une feature reste dans son dossier de feature
- `shared` contient seulement du reutilisable transverse
- `core` contient seulement du technique global et de l'infrastructure frontend transverse
- `layout` contient seulement la structure applicative globale

Exceptions autorisees :

- composants UI vraiment mutualises
- pipes, directives et utilitaires transverses
- services techniques globaux
- elements de layout

## Checks

### Structure

- verifier que la fonctionnalite est dans le bon dossier de feature
- verifier que la structure `pages / components / services / models / routes` est respectee
- verifier qu'aucun element metier de feature n'est place a tort dans `shared`, `core` ou `layout`

### Pages

- verifier que la page orchestre l'ecran sans devenir monolithique
- verifier qu'une page n'embarque pas de logique metier lourde
- verifier qu'une page n'appelle pas directement Tauri

### Components

- verifier que les composants sont bien decoupes
- verifier qu'ils restent orientes presentation ou interaction locale
- verifier qu'ils ne concentrent pas toute la logique d'un ecran

### Services

- verifier que tous les appels Tauri passent par des services Angular
- verifier qu'aucun composant ou page n'appelle Tauri directement
- verifier que les services encapsulent les details techniques

### Models

- verifier que les modeles sont separes des composants et services
- verifier que les types utilises sont coherents
- verifier que donnees d'affichage et donnees techniques ne sont pas melangees sans raison

### UX and UI

- verifier que les zones locales ouvertes se referment par re-clic
- verifier que les ecrans de type comptoir gardent une zone operationnelle principale plus large
- verifier que les details sous ligne restent sous ligne si c'est la regle de l'ecran
- verifier que les ecrans CRUD gardent le pattern `Filtres` et action principale en tete
- verifier que les boutons compacts d'action locale restent semantiques et coherents visuellement :
  - bouton `-` destructif en rouge
  - bouton `+` additif en vert
  - tailles et alignements homogenes dans une meme ligne

## Dependency rules

Respecter les dependances suivantes :

- `pages` -> `components`
- `pages` -> `services`
- `pages` -> `models`
- `components` -> `models`
- `services` -> `models`
- `shared` -> uniquement reutilisable transverse
- `core` -> uniquement technique global

Interdits :

- page ou composant appelle directement Tauri
- composant metier depend d'une autre feature sans justification
- feature deverse ses composants metier dans `shared`
- service contient du code de template ou manipule le DOM
- `layout` contient de la logique metier de feature

## Review questions

1. La feature est-elle dans le bon dossier ?
2. La structure `pages / components / services / models / routes` est-elle respectee ?
3. La page orchestre-t-elle l'ecran sans logique excessive ?
4. Les composants sont-ils bien decoupes ?
5. Tous les appels Tauri passent-ils par des services Angular ?
6. Les modeles sont-ils correctement separes ?
7. Un element mis dans `shared` est-il vraiment transverse ?
8. Les regles UX du projet sont-elles respectees ?
9. Les filtres, actions et details suivent-ils le pattern attendu ?
10. Le code Angular reste-t-il lisible et maintenable ?

## Migration rule

Si un fichier Angular appartient clairement a une feature mais se trouve dans un dossier trop global, le deplacer dans la feature concernee.

Exemples :

- `shared/components/product-form/...` -> `features/products/components/product-form/...`
- `core/services/customers.service.ts` -> `features/customers/services/customers.service.ts`
- `features/products/product-page.component.ts` -> `features/products/pages/products-page/products-page.component.ts`

Si un appel Tauri est fait directement depuis une page ou un composant, le deplacer dans un service Angular dedie.

## Output format

Toujours fournir une sortie structuree avec :

- conformite globale : `OK` ou `KO`
- resume de l'etat de la feature
- violations detectees
- fichiers concernes
- regle violee
- correctifs recommandes
- deplacements de fichiers a effectuer
- refactorings Angular a realiser

## Expected review style

Le verdict doit etre concret, actionnable et oriente correction.

Exemples :

- `KO - le composant products-page appelle directement Tauri au lieu de passer par products.service`
- `KO - le composant product-table doit etre deplace de shared vers features/products/components`
- `KO - le panneau de filtres ne se referme pas lors d'un second clic sur le bouton Filtres`
- `OK - la feature customers respecte la separation page / composants / services / modeles`
