use crate::application::commands::company::UpsertCompanyProfileCommand;
use crate::application::error::ApplicationError;
use crate::application::views::company::CompanyProfileView;
use crate::domain::model::company::CompanyProfile;
use crate::domain::port::company::CompanyRepository;

pub struct GetCompanyProfileUseCase;
pub struct UpsertCompanyProfileUseCase;

impl GetCompanyProfileUseCase {
    pub fn execute(
        repository: &impl CompanyRepository,
    ) -> Result<CompanyProfileView, ApplicationError> {
        repository
            .get()
            .map_err(ApplicationError::from)?
            .map(CompanyProfileView::from)
            .ok_or_else(|| ApplicationError::not_found("Profil entreprise introuvable."))
    }
}

impl UpsertCompanyProfileUseCase {
    pub fn execute(
        repository: &mut impl CompanyRepository,
        command: UpsertCompanyProfileCommand,
    ) -> Result<CompanyProfileView, ApplicationError> {
        let legal_name = command.legal_name.trim().to_string();
        if legal_name.is_empty() {
            return Err(ApplicationError::validation("La raison sociale est requise."));
        }

        Ok(CompanyProfileView::from(repository.save(CompanyProfile {
            legal_name,
            registration_number: command.registration_number.trim().to_string(),
            tax_identifier: command.tax_identifier.trim().to_string(),
            address: command.address.trim().to_string(),
            phone: command.phone.trim().to_string(),
            email: command.email.trim().to_lowercase(),
        })
        .map_err(ApplicationError::from)?))
    }
}
