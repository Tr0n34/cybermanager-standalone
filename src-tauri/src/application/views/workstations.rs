use crate::domain::model::workstations::Workstation;

#[derive(Clone, Debug)]
pub struct WorkstationView {
    pub id: u64,
    pub name: String,
}

impl From<Workstation> for WorkstationView {
    fn from(value: Workstation) -> Self {
        Self {
            id: value.id().0,
            name: value.name().to_string(),
        }
    }
}
