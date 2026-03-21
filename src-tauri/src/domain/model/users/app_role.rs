#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AppRole {
    Administrator,
    Employee,
}

impl AppRole {
    pub fn parse(value: &str) -> Result<Self, String> {
        match value {
            "ADMINISTRATOR" => Ok(Self::Administrator),
            "EMPLOYEE" => Ok(Self::Employee),
            _ => Err(format!("Role inconnu: {value}")),
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Administrator => "ADMINISTRATOR",
            Self::Employee => "EMPLOYEE",
        }
    }
}
