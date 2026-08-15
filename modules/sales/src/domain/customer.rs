use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct Customer {
    pub id: Uuid,
    pub tenant_id: Uuid,
    #[validate(length(min = 1, max = 255))]
    pub name: String,
    #[validate(length(min = 1, max = 20))]
    pub code: String,
    #[validate(email)]
    pub email: Option<String>,
    pub phone: Option<String>,
    pub address: Option<String>,
    pub credit_limit: Decimal,
    pub payment_terms: Option<i32>, // days
    pub is_active: bool,
}

impl Customer {
    pub fn new(tenant_id: Uuid, name: String, code: String) -> Self {
        Self {
            id: Uuid::new_v4(),
            tenant_id,
            name,
            code,
            email: None,
            phone: None,
            address: None,
            credit_limit: Decimal::ZERO,
            payment_terms: None,
            is_active: true,
        }
    }

    pub fn with_email(mut self, email: String) -> Self {
        self.email = Some(email);
        self
    }

    pub fn with_phone(mut self, phone: String) -> Self {
        self.phone = Some(phone);
        self
    }

    pub fn with_address(mut self, address: String) -> Self {
        self.address = Some(address);
        self
    }

    pub fn with_credit_limit(mut self, limit: Decimal) -> Self {
        self.credit_limit = limit;
        self
    }

    pub fn with_payment_terms(mut self, days: i32) -> Self {
        self.payment_terms = Some(days);
        self
    }

    pub fn deactivate(&mut self) {
        self.is_active = false;
    }
}
