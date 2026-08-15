use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct Sku {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub product_id: Uuid,
    #[validate(length(min = 1, max = 50))]
    pub code: String,
    pub attributes: serde_json::Value,
    pub is_active: bool,
}

impl Sku {
    pub fn new(tenant_id: Uuid, product_id: Uuid, code: String, attributes: serde_json::Value) -> Self {
        Self {
            id: Uuid::new_v4(),
            tenant_id,
            product_id,
            code,
            attributes,
            is_active: true,
        }
    }

    pub fn with_attributes(mut self, attrs: serde_json::Value) -> Self {
        self.attributes = attrs;
        self
    }

    pub fn get_attribute(&self, key: &str) -> Option<&serde_json::Value> {
        self.attributes.get(key)
    }
}
