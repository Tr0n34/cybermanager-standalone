#[derive(Clone, Debug)]
pub struct CreateWorkstationCommand {
    pub name: String,
}

#[derive(Clone, Debug)]
pub struct UpdateWorkstationCommand {
    pub id: u64,
    pub name: String,
}
