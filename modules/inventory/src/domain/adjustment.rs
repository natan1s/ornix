use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AdjustmentStatus {
    Pending,
    Approved,
    Rejected,
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct StockAdjustment {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub product_id: Uuid,
    pub warehouse_id: Uuid,
    pub location_id: Uuid,
    pub quantity_before: Decimal,
    pub quantity_after: Decimal,
    #[validate(length(min = 1, max = 1000))]
    pub reason: String,
    pub status: AdjustmentStatus,
}

impl StockAdjustment {
    pub fn new(
        tenant_id: Uuid,
        product_id: Uuid,
        warehouse_id: Uuid,
        location_id: Uuid,
        quantity_before: Decimal,
        quantity_after: Decimal,
        reason: String,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            tenant_id,
            product_id,
            warehouse_id,
            location_id,
            quantity_before,
            quantity_after,
            reason,
            status: AdjustmentStatus::Pending,
        }
    }

    pub fn difference(&self) -> Decimal {
        self.quantity_after - self.quantity_before
    }

    pub fn is_increase(&self) -> bool {
        self.quantity_after > self.quantity_before
    }

    pub fn is_decrease(&self) -> bool {
        self.quantity_after < self.quantity_before
    }

    pub fn approve(&mut self) -> Result<(), String> {
        if self.status != AdjustmentStatus::Pending {
            return Err("Only pending adjustments can be approved".to_string());
        }
        self.status = AdjustmentStatus::Approved;
        Ok(())
    }

    pub fn reject(&mut self) -> Result<(), String> {
        if self.status != AdjustmentStatus::Pending {
            return Err("Only pending adjustments can be rejected".to_string());
        }
        self.status = AdjustmentStatus::Rejected;
        Ok(())
    }
}
