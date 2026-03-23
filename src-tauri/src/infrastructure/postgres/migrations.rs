use postgres::{Client, NoTls};

const STARTUP_MIGRATIONS: &[(&str, &str)] = &[
    (
        "0001_create_core_schema.sql",
        include_str!("../../../migrations/0001_create_core_schema.sql"),
    ),
    (
        "0002_create_auth_state.sql",
        include_str!("../../../migrations/0002_create_auth_state.sql"),
    ),
    (
        "0003_add_customer_remaining_minutes.sql",
        include_str!("../../../migrations/0003_add_customer_remaining_minutes.sql"),
    ),
    (
        "0004_add_session_comment.sql",
        include_str!("../../../migrations/0004_add_session_comment.sql"),
    ),
    (
        "0005_add_workstations.sql",
        include_str!("../../../migrations/0005_add_workstations.sql"),
    ),
    (
        "0006_extend_invoices_for_tax_breakdown.sql",
        include_str!("../../../migrations/0006_extend_invoices_for_tax_breakdown.sql"),
    ),
    (
        "0007_add_customer_contact_fields.sql",
        include_str!("../../../migrations/0007_add_customer_contact_fields.sql"),
    ),
    (
        "0008_add_sale_quantity.sql",
        include_str!("../../../migrations/0008_add_sale_quantity.sql"),
    ),
    (
        "0009_add_product_types_and_vat.sql",
        include_str!("../../../migrations/0009_add_product_types_and_vat.sql"),
    ),
    (
        "0010_allow_decimal_vat_rates.sql",
        include_str!("../../../migrations/0010_allow_decimal_vat_rates.sql"),
    ),
];

pub fn run_startup_migrations(database_url: &str) -> Result<(), String> {
    let mut client = Client::connect(database_url, NoTls)
        .map_err(|error| format!("Connexion PostgreSQL migrations impossible: {error}"))?;

    client
        .batch_execute(
            "
            CREATE SCHEMA IF NOT EXISTS cybermanager;

            CREATE TABLE IF NOT EXISTS cybermanager.cm_schema_migrations (
                version VARCHAR(255) PRIMARY KEY,
                applied_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
            );
            ",
        )
        .map_err(|error| format!("Initialisation du suivi des migrations impossible: {error}"))?;

    for (version, sql) in STARTUP_MIGRATIONS {
        let already_applied = client
            .query_opt(
                "
                SELECT version
                FROM cybermanager.cm_schema_migrations
                WHERE version = $1
                ",
                &[version],
            )
            .map_err(|error| format!("Lecture de la migration {version} impossible: {error}"))?
            .is_some();

        if already_applied {
            continue;
        }

        client
            .batch_execute(sql)
            .map_err(|error| format!("Execution de la migration {version} impossible: {error}"))?;

        client
            .execute(
                "
                INSERT INTO cybermanager.cm_schema_migrations (version)
                VALUES ($1)
                ",
                &[version],
            )
            .map_err(|error| format!("Enregistrement de la migration {version} impossible: {error}"))?;
    }

    Ok(())
}
