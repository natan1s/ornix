use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct Supplier {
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
    pub payment_terms: Option<i32>,
    pub is_active: bool,
    pub lead_time_days: Option<i32>,
}

impl Supplier {
    pub fn new(tenant_id: Uuid, name: String, code: String) -> Self {
        Self {
            id: Uuid::new_v4(),
            tenant_id,
            name,
            code,
            email: None,
            phone: None,
            address: None,
            payment_terms: None,
            is_active: true,
            lead_time_days: None,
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

    pub fn with_payment_terms(mut self, days: i32) -> Self {
        self.payment_terms = Some(days);
        self
    }

    pub fn with_lead_time(mut self, days: i32) -> Self {
        self.lead_time_days = Some(days);
        self
    }

    pub fn deactivate(&mut self) {
        self.is_active = false;
    }
}
