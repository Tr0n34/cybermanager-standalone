#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CustomerId(pub u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CustomerType {
    WalkIn,
    Subscriber,
}

impl CustomerType {
    pub fn parse(value: &str) -> Result<Self, String> {
        match value.trim().to_uppercase().as_str() {
            "WALK_IN" => Ok(Self::WalkIn),
            "SUBSCRIBER" => Ok(Self::Subscriber),
            _ => Err("Le type de client est invalide.".to_string()),
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::WalkIn => "WALK_IN",
            Self::Subscriber => "SUBSCRIBER",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CustomerStatus {
    Active,
    #[allow(dead_code)]
    Archived,
}

impl CustomerStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Active => "ACTIVE",
            Self::Archived => "ARCHIVED",
        }
    }
}

#[derive(Clone, Debug)]
pub struct CustomerPurchase {
    label: String,
    amount_cents: u64,
    occurred_at: String,
}

impl CustomerPurchase {
    pub fn new(
        label: impl Into<String>,
        amount_cents: u64,
        occurred_at: impl Into<String>,
    ) -> Self {
        Self {
            label: label.into(),
            amount_cents,
            occurred_at: occurred_at.into(),
        }
    }

    pub fn label(&self) -> &str {
        &self.label
    }

    pub fn amount_cents(&self) -> u64 {
        self.amount_cents
    }

    pub fn occurred_at(&self) -> &str {
        &self.occurred_at
    }
}

#[derive(Clone, Debug)]
pub struct CustomerDebt {
    label: String,
    amount_cents: u64,
    occurred_at: String,
}

impl CustomerDebt {
    pub fn new(
        label: impl Into<String>,
        amount_cents: u64,
        occurred_at: impl Into<String>,
    ) -> Self {
        Self {
            label: label.into(),
            amount_cents,
            occurred_at: occurred_at.into(),
        }
    }

    pub fn label(&self) -> &str {
        &self.label
    }

    pub fn amount_cents(&self) -> u64 {
        self.amount_cents
    }

    pub fn occurred_at(&self) -> &str {
        &self.occurred_at
    }
}

#[derive(Clone, Debug)]
pub struct CustomerSessionComment {
    occurred_at: String,
    comment: String,
}

impl CustomerSessionComment {
    pub fn new(occurred_at: impl Into<String>, comment: impl Into<String>) -> Self {
        Self {
            occurred_at: occurred_at.into(),
            comment: comment.into(),
        }
    }

    pub fn occurred_at(&self) -> &str {
        &self.occurred_at
    }

    pub fn comment(&self) -> &str {
        &self.comment
    }
}

#[derive(Clone, Debug)]
pub struct Customer {
    id: CustomerId,
    full_name: String,
    email: Option<String>,
    phone: Option<String>,
    customer_type: CustomerType,
    status: CustomerStatus,
    current_subscription_name: Option<String>,
    remaining_minutes: i32,
    purchase_history: Vec<CustomerPurchase>,
    open_debts: Vec<CustomerDebt>,
    session_comments: Vec<CustomerSessionComment>,
}

impl Customer {
    pub fn create(
        id: CustomerId,
        full_name: impl Into<String>,
        email: Option<String>,
        phone: Option<String>,
        customer_type: CustomerType,
        current_subscription_name: Option<String>,
        remaining_minutes: i32,
    ) -> Result<Self, String> {
        let full_name = full_name.into().trim().to_string();
        let current_subscription_name = current_subscription_name
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty());
        let email = email
            .map(|value| value.trim().to_lowercase())
            .filter(|value| !value.is_empty());
        let phone = phone
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty());

        if full_name.is_empty() {
            return Err("Le nom client est requis.".to_string());
        }

        if remaining_minutes < 0 {
            return Err("Le credit restant ne peut pas etre negatif.".to_string());
        }

        let customer_type = resolve_customer_type(customer_type, remaining_minutes);

        Ok(Self {
            id,
            full_name,
            email,
            phone,
            customer_type,
            status: CustomerStatus::Active,
            current_subscription_name,
            remaining_minutes: if customer_type == CustomerType::Subscriber {
                remaining_minutes
            } else {
                0
            },
            purchase_history: Vec::new(),
            open_debts: Vec::new(),
            session_comments: Vec::new(),
        })
    }

    pub fn update(
        &mut self,
        full_name: impl Into<String>,
        email: Option<String>,
        phone: Option<String>,
        customer_type: CustomerType,
        current_subscription_name: Option<String>,
        remaining_minutes: i32,
    ) -> Result<(), String> {
        let full_name = full_name.into().trim().to_string();
        let current_subscription_name = current_subscription_name
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty());
        let email = email
            .map(|value| value.trim().to_lowercase())
            .filter(|value| !value.is_empty());
        let phone = phone
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty());

        if full_name.is_empty() {
            return Err("Le nom client est requis.".to_string());
        }

        if remaining_minutes < 0 {
            return Err("Le credit restant ne peut pas etre negatif.".to_string());
        }

        let customer_type = resolve_customer_type(customer_type, remaining_minutes);

        self.full_name = full_name;
        self.email = email;
        self.phone = phone;
        self.customer_type = customer_type;
        self.current_subscription_name = current_subscription_name;
        self.remaining_minutes = if customer_type == CustomerType::Subscriber {
            remaining_minutes
        } else {
            0
        };

        Ok(())
    }

    pub fn with_commercial_snapshot(
        mut self,
        purchase_history: Vec<CustomerPurchase>,
        open_debts: Vec<CustomerDebt>,
        session_comments: Vec<CustomerSessionComment>,
    ) -> Self {
        self.purchase_history = purchase_history;
        self.open_debts = open_debts;
        self.session_comments = session_comments;
        self
    }

    pub fn id(&self) -> CustomerId {
        self.id
    }

    pub fn full_name(&self) -> &str {
        &self.full_name
    }

    pub fn customer_type(&self) -> CustomerType {
        self.customer_type
    }

    pub fn email(&self) -> Option<&str> {
        self.email.as_deref()
    }

    pub fn phone(&self) -> Option<&str> {
        self.phone.as_deref()
    }

    pub fn status(&self) -> CustomerStatus {
        self.status
    }

    pub fn current_subscription_name(&self) -> Option<&str> {
        self.current_subscription_name.as_deref()
    }

    pub fn remaining_minutes(&self) -> i32 {
        self.remaining_minutes
    }

    pub fn consume_minutes(&mut self, consumed_minutes: i32) {
        self.remaining_minutes = (self.remaining_minutes - consumed_minutes.max(0)).max(0);
    }

    pub fn add_minutes(&mut self, added_minutes: i32) {
        self.remaining_minutes = (self.remaining_minutes + added_minutes.max(0)).max(0);
        if self.remaining_minutes > 0 {
            self.customer_type = CustomerType::Subscriber;
        }
    }

    pub fn apply_subscription_offer(&mut self, subscription_name: impl Into<String>, added_minutes: i32) {
        let subscription_name = subscription_name.into().trim().to_string();
        self.add_minutes(added_minutes);
        if !subscription_name.is_empty() && self.remaining_minutes > 0 {
            self.current_subscription_name = Some(subscription_name);
        }
    }

    pub fn purchase_history(&self) -> &[CustomerPurchase] {
        &self.purchase_history
    }

    pub fn open_debts(&self) -> &[CustomerDebt] {
        &self.open_debts
    }

    pub fn total_open_debt_cents(&self) -> u64 {
        self.open_debts.iter().map(CustomerDebt::amount_cents).sum()
    }

    pub fn session_comments(&self) -> &[CustomerSessionComment] {
        &self.session_comments
    }

    #[allow(dead_code)]
    pub fn matches_term(&self, term: &str) -> bool {
        let term = term.trim().to_lowercase();

        if term.is_empty() {
            return true;
        }

        self.full_name.to_lowercase().contains(&term)
            || self
                .current_subscription_name
                .as_deref()
                .is_some_and(|value| value.to_lowercase().contains(&term))
    }
}

fn resolve_customer_type(customer_type: CustomerType, remaining_minutes: i32) -> CustomerType {
    if remaining_minutes > 0 || customer_type == CustomerType::Subscriber {
        CustomerType::Subscriber
    } else {
        CustomerType::WalkIn
    }
}
