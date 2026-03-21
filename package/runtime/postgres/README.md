Deposer ici les binaires PostgreSQL a embarquer dans le package.

Contenu attendu :

- `bin/initdb.exe`
- `bin/pg_ctl.exe`
- `bin/pg_isready.exe`
- `bin/psql.exe`
- `bin/createdb.exe`

Ce dossier n'embarque pas les binaires eux-memes dans le repo.
Le script `Build-Package.ps1` peut aussi les copier depuis un dossier source externe via `-PostgresSource`.
