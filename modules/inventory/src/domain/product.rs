use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ProductType {
    Physical,
    Service,
    Digital,
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct Product {
    pub id: Uuid,
    pub tenant_id: Uuid,
    #[validate(length(min = 1, max = 255))]
    pub name: String,
    #[validate(length(min = 1, max = 50))]
    pub sku: String,
    #[validate(length(max = 2000))]
    pub description: Option<String>,
    pub product_type: ProductType,
    pub category_id: Option<Uuid>,
    pub unit_id: Option<Uuid>,
    pub is_active: bool,
    pub barcode: Option<String>,
}

impl Product {
    pub fn new(tenant_id: Uuid, name: String, sku: String, product_type: ProductType) -> Self {
        Self {
            id: Uuid::new_v4(),
            tenant_id,
            name,
            sku,
            description: None,
            product_type,
            category_id: None,
            unit_id: None,
            is_active: true,
            barcode: None,
        }
    }

    pub fn with_description(mut self, description: String) -> Self {
        self.description = Some(description);
        self
    }

    pub fn with_category(mut self, category_id: Uuid) -> Self {
        self.category_id = Some(category_id);
        self
    }

    pub fn with_barcode(mut self, barcode: String) -> Self {
        self.barcode = Some(barcode);
        self
    }

    pub fn is_stocked(&self) -> bool {
        matches!(self.product_type, ProductType::Physical)
    }

    pub fn deactivate(&mut self) {
        self.is_active = false;
    }
}
