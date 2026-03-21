# Package CyberManager

Ce dossier contient un squelette de packaging deployable pour livrer CyberManager avec :

- un executable Tauri
- des fichiers de configuration externes
- un runtime PostgreSQL embarque
- un bootstrap de demarrage
- une checklist d'exploitation

## Etape 1 - Structure cible

Structure attendue apres assemblage :

```text
package/
|- config/
|  |- cybermanager.conf
|  `- errors.json
|- deploy/
|  `- CyberManager/
|     |- app/
|     |- config/
|     |- data/
|     |- logs/
|     |- runtime/
|     `- scripts/
|- runtime/
|  `- postgres/
`- scripts/
   |- Build-Package.ps1
   |- Initialize-EmbeddedPostgres.ps1
   |- Package-Helpers.ps1
   `- Start-CyberManager.ps1
```

## Etape 2 - Bootstrap PostgreSQL embarque

- `Initialize-EmbeddedPostgres.ps1` initialise le cluster local dans `deploy/CyberManager/data/postgres`
- le script lit les informations de connexion depuis `config/cybermanager.conf`
- il cree le cluster, demarre PostgreSQL, verifie la disponibilite, puis cree la base si necessaire

## Etape 3 - Configuration externe

Les fichiers runtime restent externes au binaire :

- `config/cybermanager.conf`
- `config/errors.json`

Le backend cherche maintenant la configuration depuis :

1. le repertoire courant
2. le parent du repertoire courant
3. le dossier de l'executable
4. le parent du dossier de l'executable

Cela permet un lancement robuste depuis `package/deploy/CyberManager/app/CyberManager.exe`.

## Etape 4 - Build installable / package deployable

Le script `Build-Package.ps1` :

1. lance `npm run tauri:build`
2. cree `package/deploy/CyberManager`
3. copie l'executable dans `app/`
4. copie `config/` dans le package
5. copie les scripts de bootstrap
6. copie le runtime PostgreSQL si un dossier source est fourni
7. copie les installateurs Tauri generes dans `installers/` si presents

Exemple :

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\package\scripts\Build-Package.ps1 -PostgresSource "C:\pgsql"
```

## Etape 5 - Checklist de deploiement

- verifier que `runtime/postgres/bin` contient `initdb`, `pg_ctl`, `psql`, `createdb`, `pg_isready`
- adapter `config/cybermanager.conf`
- lancer `package/deploy/CyberManager/scripts/Start-CyberManager.ps1`
- verifier la creation de `data/postgres` et `logs/postgres.log`
- verifier le premier demarrage et l'application des migrations
- mettre en place une sauvegarde reguliere du dossier `data/postgres`

## Fichiers de travail

- [config/cybermanager.conf](./config/cybermanager.conf)
- [config/errors.json](./config/errors.json)
- [scripts/Build-Package.ps1](./scripts/Build-Package.ps1)
- [scripts/Initialize-EmbeddedPostgres.ps1](./scripts/Initialize-EmbeddedPostgres.ps1)
- [scripts/Start-CyberManager.ps1](./scripts/Start-CyberManager.ps1)
