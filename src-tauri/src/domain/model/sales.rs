#[derive(Clone, Debug)]
pub struct PricingRule {
    pub id: u64,
    pub hours: u32,
    pub minutes: u32,
    pub duration_minutes: u32,
    pub price_cents: u64,
    pub vat_rate_percent: u32,
}

#[derive(Clone, Debug)]
pub struct SaleRecord {
    pub id: u64,
    pub session_id: Option<u64>,
    pub customer_name: String,
    pub sale_type: String,
    pub label: String,
    pub quantity: u32,
    pub amount_cents: u64,
    pub created_at: String,
    pub debt_created: bool,
}

#[derive(Clone, Debug)]
pub struct DebtRecord {
    pub id: u64,
    pub sale_id: Option<u64>,
    pub session_id: Option<u64>,
    pub customer_name: String,
    pub label: String,
    pub amount_cents: u64,
    pub created_at: String,
    pub status: String,
}

pub fn calculate_connection_price_cents(pricing_rules: &[PricingRule], duration_minutes: u64) -> Option<u64> {
    if duration_minutes == 0 {
        return Some(0);
    }

    let mut ordered_rules = pricing_rules
        .iter()
        .filter(|rule| rule.duration_minutes > 0 && rule.price_cents > 0)
        .cloned()
        .collect::<Vec<_>>();
    ordered_rules.sort_by_key(|rule| rule.duration_minutes);

    let smallest_rule = ordered_rules.first()?.clone();
    let mut remaining_minutes = duration_minutes;
    let mut total_price_cents = 0_u64;

    for rule in ordered_rules.iter().rev() {
        let rule_duration = u64::from(rule.duration_minutes);
        if remaining_minutes < rule_duration {
            continue;
        }

        let period_count = remaining_minutes / rule_duration;
        total_price_cents = total_price_cents
            .saturating_add(period_count.saturating_mul(rule.price_cents));
        remaining_minutes %= rule_duration;
    }

    if remaining_minutes > 0 {
        let smallest_duration = u64::from(smallest_rule.duration_minutes);
        let additional_periods = remaining_minutes.div_ceil(smallest_duration);
        total_price_cents = total_price_cents
            .saturating_add(additional_periods.saturating_mul(smallest_rule.price_cents));
    }

    Some(total_price_cents)
}

#[cfg(test)]
mod tests {
    use super::{calculate_connection_price_cents, PricingRule};

    fn pricing_rule(id: u64, duration_minutes: u32, price_cents: u64) -> PricingRule {
        PricingRule {
            id,
            hours: duration_minutes / 60,
            minutes: duration_minutes % 60,
            duration_minutes,
            price_cents,
            vat_rate_percent: 20,
        }
    }

    #[test]
    fn computes_walk_in_price_by_accumulating_started_periods() {
        let pricing_rules = vec![pricing_rule(1, 10, 50), pricing_rule(2, 60, 300)];

        let price_cents = calculate_connection_price_cents(&pricing_rules, 493);

        assert_eq!(price_cents, Some(2500));
    }

    #[test]
    fn rounds_up_last_partial_period_with_smallest_rule() {
        let pricing_rules = vec![pricing_rule(1, 10, 50), pricing_rule(2, 60, 300)];

        let price_cents = calculate_connection_price_cents(&pricing_rules, 553);

        assert_eq!(price_cents, Some(2800));
    }

    #[test]
    fn returns_zero_for_zero_duration() {
        let pricing_rules = vec![pricing_rule(1, 10, 50)];

        let price_cents = calculate_connection_price_cents(&pricing_rules, 0);

        assert_eq!(price_cents, Some(0));
    }
}
