CREATE TABLE IF NOT EXISTS cybermanager.cm_workstations (
    id BIGINT PRIMARY KEY,
    name VARCHAR(255) NOT NULL UNIQUE,
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
);

ALTER TABLE cybermanager.cm_sessions
    ADD COLUMN IF NOT EXISTS workstation_id BIGINT NULL;

ALTER TABLE cybermanager.cm_sessions
    DROP CONSTRAINT IF EXISTS cm_sessions_workstation_id_fkey;

ALTER TABLE cybermanager.cm_sessions
    ADD CONSTRAINT cm_sessions_workstation_id_fkey
        FOREIGN KEY (workstation_id) REFERENCES cybermanager.cm_workstations(id)
        ON DELETE SET NULL;
