use crate::domain::model::company::CompanyProfile;

#[derive(Clone, Debug)]
pub struct CompanyProfileView {
    pub legal_name: String,
    pub registration_number: String,
    pub tax_identifier: String,
    pub address: String,
    pub phone: String,
    pub email: String,
}

impl From<CompanyProfile> for CompanyProfileView {
    fn from(value: CompanyProfile) -> Self {
        Self {
            legal_name: value.legal_name,
            registration_number: value.registration_number,
            tax_identifier: value.tax_identifier,
            address: value.address,
            phone: value.phone,
            email: value.email,
        }
    }
}
