use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Stock {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub product_id: Uuid,
    pub warehouse_id: Uuid,
    pub location_id: Uuid,
    pub quantity_on_hand: Decimal,
    pub quantity_reserved: Decimal,
    pub quantity_available: Decimal,
    pub reorder_point: Decimal,
    pub reorder_quantity: Decimal,
}

impl Stock {
    pub fn new(
        tenant_id: Uuid,
        product_id: Uuid,
        warehouse_id: Uuid,
        location_id: Uuid,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            tenant_id,
            product_id,
            warehouse_id,
            location_id,
            quantity_on_hand: Decimal::ZERO,
            quantity_reserved: Decimal::ZERO,
            quantity_available: Decimal::ZERO,
            reorder_point: Decimal::ZERO,
            reorder_quantity: Decimal::ZERO,
        }
    }

    pub fn add_quantity(&mut self, quantity: Decimal) {
        self.quantity_on_hand += quantity;
        self.recalculate_available();
    }

    pub fn subtract_quantity(&mut self, quantity: Decimal) -> Result<(), String> {
        if self.quantity_on_hand < quantity {
            return Err("Insufficient stock on hand".to_string());
        }
        self.quantity_on_hand -= quantity;
        self.recalculate_available();
        Ok(())
    }

    pub fn reserve(&mut self, quantity: Decimal) -> Result<(), String> {
        if self.quantity_available < quantity {
            return Err("Insufficient available stock to reserve".to_string());
        }
        self.quantity_reserved += quantity;
        self.recalculate_available();
        Ok(())
    }

    pub fn release_reservation(&mut self, quantity: Decimal) -> Result<(), String> {
        if self.quantity_reserved < quantity {
            return Err("Cannot release more than reserved quantity".to_string());
        }
        self.quantity_reserved -= quantity;
        self.recalculate_available();
        Ok(())
    }

    pub fn needs_reorder(&self) -> bool {
        self.quantity_available <= self.reorder_point
    }

    fn recalculate_available(&mut self) {
        self.quantity_available = self.quantity_on_hand - self.quantity_reserved;
    }
}
