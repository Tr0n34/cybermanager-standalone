use crate::application::commands::company::UpsertCompanyProfileCommand;
use crate::application::views::company::CompanyProfileView;
use crate::tauri::dto::company::CompanyProfileDto;

pub fn to_upsert_company_profile_command(dto: CompanyProfileDto) -> UpsertCompanyProfileCommand {
    UpsertCompanyProfileCommand {
        legal_name: dto.legal_name,
        registration_number: dto.registration_number,
        tax_identifier: dto.tax_identifier,
        address: dto.address,
        phone: dto.phone,
        email: dto.email,
    }
}

pub fn to_company_profile_dto(view: CompanyProfileView) -> CompanyProfileDto {
    CompanyProfileDto {
        legal_name: view.legal_name,
        registration_number: view.registration_number,
        tax_identifier: view.tax_identifier,
        address: view.address,
        phone: view.phone,
        email: view.email,
    }
}
