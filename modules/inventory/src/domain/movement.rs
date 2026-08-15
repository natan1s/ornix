use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum MovementType {
    Transfer,
    Receipt,
    Issue,
    Adjustment,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StockMovement {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub product_id: Uuid,
    pub from_location_id: Option<Uuid>,
    pub to_location_id: Option<Uuid>,
    pub quantity: Decimal,
    pub movement_type: MovementType,
    pub reference_type: Option<String>,
    pub reference_id: Option<Uuid>,
}

impl StockMovement {
    pub fn transfer(
        tenant_id: Uuid,
        product_id: Uuid,
        from_location_id: Uuid,
        to_location_id: Uuid,
        quantity: Decimal,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            tenant_id,
            product_id,
            from_location_id: Some(from_location_id),
            to_location_id: Some(to_location_id),
            quantity,
            movement_type: MovementType::Transfer,
            reference_type: None,
            reference_id: None,
        }
    }

    pub fn receipt(
        tenant_id: Uuid,
        product_id: Uuid,
        to_location_id: Uuid,
        quantity: Decimal,
        reference_type: String,
        reference_id: Uuid,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            tenant_id,
            product_id,
            from_location_id: None,
            to_location_id: Some(to_location_id),
            quantity,
            movement_type: MovementType::Receipt,
            reference_type: Some(reference_type),
            reference_id: Some(reference_id),
        }
    }

    pub fn issue(
        tenant_id: Uuid,
        product_id: Uuid,
        from_location_id: Uuid,
        quantity: Decimal,
        reference_type: String,
        reference_id: Uuid,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            tenant_id,
            product_id,
            from_location_id: Some(from_location_id),
            to_location_id: None,
            quantity,
            movement_type: MovementType::Issue,
            reference_type: Some(reference_type),
            reference_id: Some(reference_id),
        }
    }

    pub fn with_reference(mut self, reference_type: String, reference_id: Uuid) -> Self {
        self.reference_type = Some(reference_type);
        self.reference_id = Some(reference_id);
        self
    }
}
