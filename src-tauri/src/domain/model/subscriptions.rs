#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SubscriptionOfferId(pub u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SubscriptionOfferStatus {
    Active,
    Disabled,
}

impl SubscriptionOfferStatus {
    pub fn parse(value: &str) -> Result<Self, String> {
        match value.trim().to_uppercase().as_str() {
            "ACTIVE" => Ok(Self::Active),
            "DISABLED" => Ok(Self::Disabled),
            _ => Err("Le statut offre est invalide.".to_string()),
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Active => "ACTIVE",
            Self::Disabled => "DISABLED",
        }
    }
}

#[derive(Clone, Debug)]
pub struct SubscriptionOffer {
    id: SubscriptionOfferId,
    name: String,
    price_cents: u64,
    included_minutes: u32,
    vat_rate_percent: u32,
    status: SubscriptionOfferStatus,
}

impl SubscriptionOffer {
    pub fn create(
        id: SubscriptionOfferId,
        name: impl Into<String>,
        price_cents: u64,
        included_minutes: u32,
        vat_rate_percent: u32,
    ) -> Result<Self, String> {
        let name = name.into().trim().to_string();

        if name.is_empty() {
            return Err("Le libelle de l'offre est requis.".to_string());
        }

        if price_cents == 0 {
            return Err("Le prix de l'offre doit etre strictement positif.".to_string());
        }

        if included_minutes == 0 {
            return Err("La duree incluse doit etre strictement positive.".to_string());
        }

        if vat_rate_percent > 100 {
            return Err("La TVA de l'offre doit etre comprise entre 0 et 100%.".to_string());
        }

        Ok(Self {
            id,
            name,
            price_cents,
            included_minutes,
            vat_rate_percent,
            status: SubscriptionOfferStatus::Active,
        })
    }

    pub fn update(
        &mut self,
        name: impl Into<String>,
        price_cents: u64,
        included_minutes: u32,
        vat_rate_percent: u32,
    ) -> Result<(), String> {
        let name = name.into().trim().to_string();

        if name.is_empty() {
            return Err("Le libelle de l'offre est requis.".to_string());
        }

        if price_cents == 0 {
            return Err("Le prix de l'offre doit etre strictement positif.".to_string());
        }

        if included_minutes == 0 {
            return Err("La duree incluse doit etre strictement positive.".to_string());
        }

        if vat_rate_percent > 100 {
            return Err("La TVA de l'offre doit etre comprise entre 0 et 100%.".to_string());
        }

        self.name = name;
        self.price_cents = price_cents;
        self.included_minutes = included_minutes;
        self.vat_rate_percent = vat_rate_percent;

        Ok(())
    }

    pub fn enable(&mut self) {
        self.status = SubscriptionOfferStatus::Active;
    }

    pub fn disable(&mut self) {
        self.status = SubscriptionOfferStatus::Disabled;
    }

    pub fn id(&self) -> SubscriptionOfferId {
        self.id
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn price_cents(&self) -> u64 {
        self.price_cents
    }

    pub fn included_minutes(&self) -> u32 {
        self.included_minutes
    }

    pub fn vat_rate_percent(&self) -> u32 {
        self.vat_rate_percent
    }

    pub fn status(&self) -> SubscriptionOfferStatus {
        self.status
    }

    #[allow(dead_code)]
    pub fn matches_term(&self, term: &str) -> bool {
        let term = term.trim().to_lowercase();

        term.is_empty() || self.name.to_lowercase().contains(&term)
    }
}
