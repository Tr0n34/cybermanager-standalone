#[derive(Clone, Debug)]
pub struct StartSessionCommand {
    pub customer_name: String,
    pub customer_type: String,
}

#[derive(Clone, Debug)]
pub struct UpdateSessionCommentCommand {
    pub id: u64,
    pub comment: String,
}

#[derive(Clone, Debug)]
pub struct UpdateSessionWorkstationCommand {
    pub id: u64,
    pub workstation_id: Option<u64>,
}
