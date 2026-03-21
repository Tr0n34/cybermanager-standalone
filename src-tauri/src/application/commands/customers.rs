#[derive(Clone, Debug)]
pub struct CreateCustomerCommand {
    pub full_name: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub customer_type: String,
    pub subscription_offer_id: Option<u64>,
}

#[derive(Clone, Debug)]
pub struct UpdateCustomerCommand {
    pub id: u64,
    pub full_name: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub customer_type: String,
    pub subscription_offer_id: Option<u64>,
}
