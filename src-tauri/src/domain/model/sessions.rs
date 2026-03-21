#[derive(Clone, Debug)]
pub struct SessionRecord {
    pub id: u64,
    pub customer_name: String,
    pub customer_email: Option<String>,
    pub customer_phone: Option<String>,
    pub customer_type: String,
    pub workstation_id: Option<u64>,
    pub workstation_name: Option<String>,
    pub comment: String,
    pub state: String,
    pub credit_minutes: i32,
    pub amount_due_cents: u64,
    pub consumed_seconds: u32,
    pub consumed_minutes: u32,
    pub started_at: String,
    pub ended_at: Option<String>,
    pub paused: bool,
}
