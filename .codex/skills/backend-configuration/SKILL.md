---
name: backend-configuration
description: Gérer et revoir la configuration runtime backend de CyberManager. Utiliser cette skill dès qu'un changement touche les fichiers de configuration, le chargement de configuration au démarrage, les variables requises pour lancer Tauri/Rust, ou la résolution des chemins entre la racine du repo et `src-tauri`.
---

# Backend Configuration

## Overview

Appliquer les règles de configuration runtime backend de CyberManager.

Traiter la configuration comme une entrée externe obligatoire au démarrage, jamais comme un fallback implicite ou un exemple réutilisé en production.

## Runtime rules

- Utiliser un vrai fichier de configuration runtime versionné : `config/cybermanager.conf`
- Supporter aussi `src-tauri/config/cybermanager.conf` quand l'application est lancée depuis `src-tauri`
- Résoudre les deux emplacements explicitement dans le code de chargement
- Prioriser le fichier le plus proche du répertoire courant de lancement
- Garder le comportement de démarrage strict : si la configuration requise manque, l'application échoue au boot
- Ne jamais utiliser `.env.example` comme source runtime
- Ne jamais ajouter de valeurs par défaut métier ou de repository pour masquer une configuration absente
- La base de données reste obligatoire au démarrage si l'application en dépend pour construire son état

## Expected file layout

Emplacements à prendre en charge :

- `config/cybermanager.conf`
- `src-tauri/config/cybermanager.conf`

Fichiers à ne pas traiter comme configuration runtime :

- `.env.example`
- fichiers `*.example`
- documentation

## Loading rules

Quand tu modifies le chargement de configuration :

1. Chercher d'abord `config/cybermanager.conf` relatif au répertoire courant
2. Si le répertoire courant est `src-tauri`, chercher aussi le fichier dans le parent du repo
3. Si les deux existent, utiliser celui du répertoire courant avant celui du parent
4. Extraire uniquement des clés explicitement supportées
5. Faire échouer le démarrage si une clé requise est absente ou vide

## Startup error rules

- Les messages d'erreur de démarrage doivent pointer vers `config/cybermanager.conf`
- Le message doit indiquer quelle variable est requise
- Ne pas masquer une erreur de configuration derrière un fallback silencieux
- Ne pas transformer une erreur de boot en démarrage partiel si la base est requise

## Review checklist

Vérifier systématiquement :

1. Le runtime ne lit plus `.env.example`
2. Les emplacements `config/` racine et `src-tauri/config/` sont bien pris en charge
3. La priorité entre les deux chemins est déterministe
4. Les variables requises au démarrage sont contrôlées explicitement
5. Aucun repository n'est initialisé avec une valeur par défaut
6. Le boot échoue si la configuration ou PostgreSQL est indisponible
7. Les messages d'erreur de boot sont actionnables

## Implementation guidance

- Garder le code de chargement dans `src-tauri/src/infrastructure/configuration`
- Garder la validation de configuration au moment de construire `AppState`
- Si la configuration grossit, étendre `AppConfig` avec de nouveaux champs explicites au lieu d'utiliser une map générique
- Si tu ajoutes une nouvelle variable requise, mettre à jour `config/cybermanager.conf` en même temps

## Output format

Quand tu proposes un changement de configuration backend, fournir :

- les règles de chargement appliquées
- les fichiers modifiés
- l'ordre de priorité entre les emplacements supportés
- les variables requises au démarrage
- les points de vigilance de boot
