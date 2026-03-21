use crate::domain::model::customers::{
    Customer, CustomerDebt, CustomerPurchase, CustomerSessionComment,
};

#[derive(Clone, Debug)]
pub struct CustomerSummaryView {
    pub id: u64,
    pub full_name: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub customer_type: String,
    pub status: String,
    pub current_subscription_name: Option<String>,
    pub remaining_minutes: i32,
    pub open_debt_cents: u64,
}

#[derive(Clone, Debug)]
pub struct CustomerPurchaseView {
    pub label: String,
    pub amount_cents: u64,
    pub occurred_at: String,
}

#[derive(Clone, Debug)]
pub struct CustomerDebtView {
    pub label: String,
    pub amount_cents: u64,
    pub occurred_at: String,
}

#[derive(Clone, Debug)]
pub struct CustomerSessionCommentView {
    pub occurred_at: String,
    pub comment: String,
}

#[derive(Clone, Debug)]
pub struct CustomerDetailsView {
    pub id: u64,
    pub full_name: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub customer_type: String,
    pub status: String,
    pub current_subscription_name: Option<String>,
    pub remaining_minutes: i32,
    pub open_debt_cents: u64,
    pub purchase_history: Vec<CustomerPurchaseView>,
    pub open_debts: Vec<CustomerDebtView>,
    pub session_comments: Vec<CustomerSessionCommentView>,
}

impl From<CustomerPurchase> for CustomerPurchaseView {
    fn from(value: CustomerPurchase) -> Self {
        Self {
            label: value.label().to_string(),
            amount_cents: value.amount_cents(),
            occurred_at: value.occurred_at().to_string(),
        }
    }
}

impl From<CustomerDebt> for CustomerDebtView {
    fn from(value: CustomerDebt) -> Self {
        Self {
            label: value.label().to_string(),
            amount_cents: value.amount_cents(),
            occurred_at: value.occurred_at().to_string(),
        }
    }
}

impl From<CustomerSessionComment> for CustomerSessionCommentView {
    fn from(value: CustomerSessionComment) -> Self {
        Self {
            occurred_at: value.occurred_at().to_string(),
            comment: value.comment().to_string(),
        }
    }
}

impl From<Customer> for CustomerSummaryView {
    fn from(customer: Customer) -> Self {
        Self {
            id: customer.id().0,
            full_name: customer.full_name().to_string(),
            email: customer.email().map(str::to_string),
            phone: customer.phone().map(str::to_string),
            customer_type: customer.customer_type().as_str().to_string(),
            status: customer.status().as_str().to_string(),
            current_subscription_name: customer.current_subscription_name().map(str::to_string),
            remaining_minutes: customer.remaining_minutes(),
            open_debt_cents: customer.total_open_debt_cents(),
        }
    }
}

impl From<Customer> for CustomerDetailsView {
    fn from(customer: Customer) -> Self {
        Self {
            id: customer.id().0,
            full_name: customer.full_name().to_string(),
            email: customer.email().map(str::to_string),
            phone: customer.phone().map(str::to_string),
            customer_type: customer.customer_type().as_str().to_string(),
            status: customer.status().as_str().to_string(),
            current_subscription_name: customer.current_subscription_name().map(str::to_string),
            remaining_minutes: customer.remaining_minutes(),
            open_debt_cents: customer.total_open_debt_cents(),
            purchase_history: customer
                .purchase_history()
                .iter()
                .cloned()
                .map(CustomerPurchaseView::from)
                .collect(),
            open_debts: customer
                .open_debts()
                .iter()
                .cloned()
                .map(CustomerDebtView::from)
                .collect(),
            session_comments: customer
                .session_comments()
                .iter()
                .cloned()
                .map(CustomerSessionCommentView::from)
                .collect(),
        }
    }
}
