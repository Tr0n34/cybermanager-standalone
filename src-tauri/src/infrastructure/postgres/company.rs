use std::sync::Mutex;

use postgres::{Client, NoTls};

use crate::domain::error::DomainError;
use crate::domain::model::company::CompanyProfile;
use crate::domain::port::company::CompanyRepository;
use crate::infrastructure::postgres::error::{lock_client, map_connection_error, map_query_error};

pub struct PostgresCompanyRepository {
    client: Mutex<Client>,
}

impl PostgresCompanyRepository {
    pub fn new(database_url: &str) -> Result<Self, String> {
        let client = Client::connect(database_url, NoTls)
            .map_err(|error| map_connection_error("Connexion PostgreSQL societe impossible", error))?;
        Ok(Self {
            client: Mutex::new(client),
        })
    }
}

impl CompanyRepository for PostgresCompanyRepository {
    fn get(&self) -> Result<Option<CompanyProfile>, DomainError> {
        let mut client = lock_client(&self.client, "Acces PostgreSQL societe impossible")?;
        Ok(client
            .query_opt(
                "
                SELECT legal_name, registration_number, tax_identifier, address, phone, email
                FROM cybermanager.cm_company_profile
                WHERE id = 1
                ",
                &[],
            )
            .map_err(|error| map_query_error("Lecture du profil societe impossible", error))?
            .map(|row| CompanyProfile {
                legal_name: row.get("legal_name"),
                registration_number: row.get("registration_number"),
                tax_identifier: row.get("tax_identifier"),
                address: row.get("address"),
                phone: row.get("phone"),
                email: row.get("email"),
            }))
    }

    fn save(&mut self, profile: CompanyProfile) -> Result<CompanyProfile, DomainError> {
        let mut client = lock_client(&self.client, "Acces PostgreSQL societe impossible")?;
        client
            .execute(
                "
                INSERT INTO cybermanager.cm_company_profile
                    (id, legal_name, registration_number, tax_identifier, address, phone, email)
                VALUES (1, $1, $2, $3, $4, $5, $6)
                ON CONFLICT (id) DO UPDATE
                SET legal_name = EXCLUDED.legal_name,
                    registration_number = EXCLUDED.registration_number,
                    tax_identifier = EXCLUDED.tax_identifier,
                    address = EXCLUDED.address,
                    phone = EXCLUDED.phone,
                    email = EXCLUDED.email
                ",
                &[
                    &profile.legal_name,
                    &profile.registration_number,
                    &profile.tax_identifier,
                    &profile.address,
                    &profile.phone,
                    &profile.email,
                ],
            )
            .map_err(|error| map_query_error("Sauvegarde du profil societe impossible", error))?;
        Ok(profile)
    }
}
