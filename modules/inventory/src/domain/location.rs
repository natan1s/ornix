use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum LocationType {
    Picking,
    Storage,
    Receiving,
    Shipping,
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct Location {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub warehouse_id: Uuid,
    #[validate(length(min = 1, max = 20))]
    pub code: String,
    #[validate(length(min = 1, max = 255))]
    pub name: String,
    pub location_type: LocationType,
}

impl Location {
    pub fn new(tenant_id: Uuid, warehouse_id: Uuid, code: String, name: String, location_type: LocationType) -> Self {
        Self {
            id: Uuid::new_v4(),
            tenant_id,
            warehouse_id,
            code,
            name,
            location_type,
        }
    }

    pub fn is_receiving(&self) -> bool {
        matches!(self.location_type, LocationType::Receiving)
    }

    pub fn is_shipping(&self) -> bool {
        matches!(self.location_type, LocationType::Shipping)
    }
}
