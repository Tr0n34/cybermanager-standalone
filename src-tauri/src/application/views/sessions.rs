use crate::domain::model::sessions::SessionRecord;

#[derive(Clone, Debug)]
pub struct SessionView {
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

impl From<SessionRecord> for SessionView {
    fn from(value: SessionRecord) -> Self {
        Self {
            id: value.id,
            customer_name: value.customer_name,
            customer_email: value.customer_email,
            customer_phone: value.customer_phone,
            customer_type: value.customer_type,
            workstation_id: value.workstation_id,
            workstation_name: value.workstation_name,
            comment: value.comment,
            state: value.state,
            credit_minutes: value.credit_minutes,
            amount_due_cents: value.amount_due_cents,
            consumed_seconds: value.consumed_seconds,
            consumed_minutes: value.consumed_minutes,
            started_at: value.started_at,
            ended_at: value.ended_at,
            paused: value.paused,
        }
    }
}
