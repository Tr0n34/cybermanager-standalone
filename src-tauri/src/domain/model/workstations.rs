#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WorkstationId(pub u64);

#[derive(Clone, Debug)]
pub struct Workstation {
    id: WorkstationId,
    name: String,
}

impl Workstation {
    pub fn create(id: WorkstationId, name: impl Into<String>) -> Result<Self, String> {
        let name = sanitize_name(name)?;
        Ok(Self { id, name })
    }

    pub fn update_name(&mut self, name: impl Into<String>) -> Result<(), String> {
        self.name = sanitize_name(name)?;
        Ok(())
    }

    pub fn id(&self) -> WorkstationId {
        self.id
    }

    pub fn name(&self) -> &str {
        &self.name
    }
}

fn sanitize_name(name: impl Into<String>) -> Result<String, String> {
    let name = name.into().trim().to_string();
    if name.is_empty() {
        return Err("Le nom du poste est requis.".to_string());
    }
    Ok(name)
}
