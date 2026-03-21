#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProductId(pub u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProductStatus {
    Active,
    Disabled,
}

impl ProductStatus {
    pub fn parse(value: &str) -> Result<Self, String> {
        match value.trim().to_uppercase().as_str() {
            "ACTIVE" => Ok(Self::Active),
            "DISABLED" => Ok(Self::Disabled),
            _ => Err("Le statut produit est invalide.".to_string()),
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
pub struct Product {
    id: ProductId,
    name: String,
    category: String,
    price_cents: u64,
    status: ProductStatus,
}

impl Product {
    pub fn create(
        id: ProductId,
        name: impl Into<String>,
        category: impl Into<String>,
        price_cents: u64,
    ) -> Result<Self, String> {
        let name = name.into().trim().to_string();
        let category = category.into().trim().to_string();

        if name.is_empty() {
            return Err("Le nom produit est requis.".to_string());
        }

        if category.is_empty() {
            return Err("La categorie produit est requise.".to_string());
        }

        if price_cents == 0 {
            return Err("Le prix produit doit etre strictement positif.".to_string());
        }

        Ok(Self {
            id,
            name,
            category,
            price_cents,
            status: ProductStatus::Active,
        })
    }

    pub fn update(
        &mut self,
        name: impl Into<String>,
        category: impl Into<String>,
        price_cents: u64,
    ) -> Result<(), String> {
        let name = name.into().trim().to_string();
        let category = category.into().trim().to_string();

        if name.is_empty() {
            return Err("Le nom produit est requis.".to_string());
        }

        if category.is_empty() {
            return Err("La categorie produit est requise.".to_string());
        }

        if price_cents == 0 {
            return Err("Le prix produit doit etre strictement positif.".to_string());
        }

        self.name = name;
        self.category = category;
        self.price_cents = price_cents;

        Ok(())
    }

    pub fn enable(&mut self) {
        self.status = ProductStatus::Active;
    }

    pub fn disable(&mut self) {
        self.status = ProductStatus::Disabled;
    }

    pub fn id(&self) -> ProductId {
        self.id
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn category(&self) -> &str {
        &self.category
    }

    pub fn price_cents(&self) -> u64 {
        self.price_cents
    }

    pub fn status(&self) -> ProductStatus {
        self.status
    }

    #[allow(dead_code)]
    pub fn matches_term(&self, term: &str) -> bool {
        let term = term.trim().to_lowercase();

        if term.is_empty() {
            return true;
        }

        self.name.to_lowercase().contains(&term) || self.category.to_lowercase().contains(&term)
    }
}
