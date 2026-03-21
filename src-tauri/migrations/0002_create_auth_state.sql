CREATE SCHEMA IF NOT EXISTS cybermanager;

CREATE TABLE IF NOT EXISTS cybermanager.cm_auth_state (
    id SMALLINT PRIMARY KEY DEFAULT 1,
    username VARCHAR(255) NOT NULL,
    display_name VARCHAR(255) NOT NULL,
    roles TEXT NOT NULL,
    authenticated BOOLEAN NOT NULL DEFAULT FALSE,
    CONSTRAINT cm_auth_state_singleton CHECK (id = 1)
);
