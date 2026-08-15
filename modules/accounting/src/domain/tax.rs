use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TaxType {
    Vat,
    SalesTax,
    Withholding,
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct TaxRate {
    pub id: Uuid,
    pub tenant_id: Uuid,
    #[validate(length(min = 1, max = 255))]
    pub name: String,
    pub rate: Decimal,
    pub tax_type: TaxType,
    pub is_active: bool,
}

impl TaxRate {
    pub fn new(tenant_id: Uuid, name: String, rate: Decimal, tax_type: TaxType) -> Self {
        Self {
            id: Uuid::new_v4(),
            tenant_id,
            name,
            rate,
            tax_type,
            is_active: true,
        }
    }

    pub fn calculate_tax(&self, amount: Decimal) -> Decimal {
        amount * self.rate / rust_decimal::Decimal::ONE_HUNDRED
    }

    pub fn deactivate(&mut self) {
        self.is_active = false;
    }
}
