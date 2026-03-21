# PostgreSQL migrations

These scripts align the database schema with the current Rust repositories, not with the legacy `uuid` / `numeric` schema that already exists in Docker.

Files:

- `0000_drop_legacy_cm_schema.sql`: drops the existing legacy `cm_*` tables in dependency order
- `0001_create_core_schema.sql`: recreates the core schema expected by the current repositories using integer identifiers and `*_cents` amounts

Current limitation:

- the Tauri runtime is not wired to PostgreSQL yet, so these migrations prepare the database but do not switch the application off the in-memory repositories by themselves

Suggested execution:

```powershell
docker exec -i -e PGPASSWORD=cybermanager cybermanager-db psql -U cybermanager -d cybermanager < src-tauri/migrations/0000_drop_legacy_cm_schema.sql
docker exec -i -e PGPASSWORD=cybermanager cybermanager-db psql -U cybermanager -d cybermanager < src-tauri/migrations/0001_create_core_schema.sql
```
