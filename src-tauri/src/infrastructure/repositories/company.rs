use crate::domain::error::DomainError;
use crate::domain::model::company::CompanyProfile;
use crate::domain::port::company::CompanyRepository;

pub struct InMemoryCompanyRepository {
    profile: Option<CompanyProfile>,
}

impl Default for InMemoryCompanyRepository {
    fn default() -> Self {
        Self { profile: None }
    }
}

impl CompanyRepository for InMemoryCompanyRepository {
    fn get(&self) -> Result<Option<CompanyProfile>, DomainError> {
        Ok(self.profile.clone())
    }

    fn save(&mut self, profile: CompanyProfile) -> Result<CompanyProfile, DomainError> {
        self.profile = Some(profile.clone());
        Ok(profile)
    }
}
