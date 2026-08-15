use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct Warehouse {
    pub id: Uuid,
    pub tenant_id: Uuid,
    #[validate(length(min = 1, max = 255))]
    pub name: String,
    #[validate(length(min = 1, max = 20))]
    pub code: String,
    pub address: Option<String>,
    pub is_active: bool,
}

impl Warehouse {
    pub fn new(tenant_id: Uuid, name: String, code: String) -> Self {
        Self {
            id: Uuid::new_v4(),
            tenant_id,
            name,
            code,
            address: None,
            is_active: true,
        }
    }

    pub fn with_address(mut self, address: String) -> Self {
        self.address = Some(address);
        self
    }

    pub fn deactivate(&mut self) {
        self.is_active = false;
    }
}
