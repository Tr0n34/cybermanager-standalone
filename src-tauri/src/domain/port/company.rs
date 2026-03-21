use crate::domain::error::DomainError;
use crate::domain::model::company::CompanyProfile;

pub trait CompanyRepository {
    fn get(&self) -> Result<Option<CompanyProfile>, DomainError>;
    fn save(&mut self, profile: CompanyProfile) -> Result<CompanyProfile, DomainError>;
}
