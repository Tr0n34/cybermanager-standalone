use std::sync::{Mutex, MutexGuard};

use crate::application::error::ApplicationError;
use crate::infrastructure::configuration::AppConfig;
use crate::infrastructure::postgres::auth::PostgresAuthRepository;
use crate::infrastructure::postgres::company::PostgresCompanyRepository;
use crate::infrastructure::postgres::customers::PostgresCustomerRepository;
use crate::infrastructure::postgres::invoices::PostgresInvoiceRepository;
use crate::infrastructure::postgres::products::PostgresProductRepository;
use crate::infrastructure::postgres::sales::PostgresSalesRepository;
use crate::infrastructure::postgres::sessions::PostgresSessionRepository;
use crate::infrastructure::postgres::subscriptions::PostgresSubscriptionOfferRepository;
use crate::infrastructure::postgres::users::PostgresUserRepository;
use crate::infrastructure::postgres::workstations::PostgresWorkstationRepository;

pub struct AppState {
    auth_repository: Mutex<PostgresAuthRepository>,
    company_repository: Mutex<PostgresCompanyRepository>,
    customers_repository: Mutex<PostgresCustomerRepository>,
    invoices_repository: Mutex<PostgresInvoiceRepository>,
    products_repository: Mutex<PostgresProductRepository>,
    sales_repository: Mutex<PostgresSalesRepository>,
    sessions_repository: Mutex<PostgresSessionRepository>,
    subscriptions_repository: Mutex<PostgresSubscriptionOfferRepository>,
    users_repository: Mutex<PostgresUserRepository>,
    workstations_repository: Mutex<PostgresWorkstationRepository>,
}

impl AppState {
    pub fn new(config: &AppConfig) -> Result<Self, String> {
        let database_url = config
            .database_url
            .as_ref()
            .filter(|value| !value.trim().is_empty())
            .map(String::as_str)
            .ok_or_else(|| {
                "La configuration runtime est incomplete. Renseignez CYBERMANAGER_DATABASE_URL dans config/cybermanager.conf.".to_string()
            })?;

        Ok(Self {
            auth_repository: Mutex::new(PostgresAuthRepository::new(database_url)?),
            company_repository: Mutex::new(PostgresCompanyRepository::new(database_url)?),
            customers_repository: Mutex::new(PostgresCustomerRepository::new(database_url)?),
            invoices_repository: Mutex::new(PostgresInvoiceRepository::new(database_url)?),
            products_repository: Mutex::new(PostgresProductRepository::new(database_url)?),
            sales_repository: Mutex::new(PostgresSalesRepository::new(database_url)?),
            sessions_repository: Mutex::new(PostgresSessionRepository::new(database_url)?),
            subscriptions_repository: Mutex::new(PostgresSubscriptionOfferRepository::new(database_url)?),
            users_repository: Mutex::new(PostgresUserRepository::new(database_url)?),
            workstations_repository: Mutex::new(PostgresWorkstationRepository::new(database_url)?),
        })
    }

    pub fn auth_repository(&self) -> Result<MutexGuard<'_, PostgresAuthRepository>, ApplicationError> {
        self.auth_repository.lock().map_err(Self::to_lock_error)
    }

    pub fn company_repository(&self) -> Result<MutexGuard<'_, PostgresCompanyRepository>, ApplicationError> {
        self.company_repository.lock().map_err(Self::to_lock_error)
    }

    pub fn customers_repository(&self) -> Result<MutexGuard<'_, PostgresCustomerRepository>, ApplicationError> {
        self.customers_repository.lock().map_err(Self::to_lock_error)
    }

    pub fn invoices_repository(&self) -> Result<MutexGuard<'_, PostgresInvoiceRepository>, ApplicationError> {
        self.invoices_repository.lock().map_err(Self::to_lock_error)
    }

    pub fn products_repository(&self) -> Result<MutexGuard<'_, PostgresProductRepository>, ApplicationError> {
        self.products_repository.lock().map_err(Self::to_lock_error)
    }

    pub fn sales_repository(&self) -> Result<MutexGuard<'_, PostgresSalesRepository>, ApplicationError> {
        self.sales_repository.lock().map_err(Self::to_lock_error)
    }

    pub fn sessions_repository(&self) -> Result<MutexGuard<'_, PostgresSessionRepository>, ApplicationError> {
        self.sessions_repository.lock().map_err(Self::to_lock_error)
    }

    pub fn subscriptions_repository(
        &self,
    ) -> Result<MutexGuard<'_, PostgresSubscriptionOfferRepository>, ApplicationError> {
        self.subscriptions_repository.lock().map_err(Self::to_lock_error)
    }

    pub fn users_repository(&self) -> Result<MutexGuard<'_, PostgresUserRepository>, ApplicationError> {
        self.users_repository.lock().map_err(Self::to_lock_error)
    }

    pub fn workstations_repository(
        &self,
    ) -> Result<MutexGuard<'_, PostgresWorkstationRepository>, ApplicationError> {
        self.workstations_repository.lock().map_err(Self::to_lock_error)
    }

    fn to_lock_error<T>(_: std::sync::PoisonError<MutexGuard<'_, T>>) -> ApplicationError {
        ApplicationError::service_unavailable("Etat applicatif PostgreSQL verrouille.")
    }
}
