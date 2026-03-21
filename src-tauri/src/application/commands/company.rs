#[derive(Clone, Debug)]
pub struct UpsertCompanyProfileCommand {
    pub legal_name: String,
    pub registration_number: String,
    pub tax_identifier: String,
    pub address: String,
    pub phone: String,
    pub email: String,
}
