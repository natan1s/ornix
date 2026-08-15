use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::domain::*;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProductCreated {
    pub product_id: Uuid,
    pub tenant_id: Uuid,
    pub name: String,
    pub sku: String,
    pub product_type: ProductType,
    pub occurred_at: DateTime<Utc>,
}

impl ProductCreated {
    pub fn new(product: &Product) -> Self {
        Self {
            product_id: product.id,
            tenant_id: product.tenant_id,
            name: product.name.clone(),
            sku: product.sku.clone(),
            product_type: product.product_type.clone(),
            occurred_at: Utc::now(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StockAdjusted {
    pub product_id: Uuid,
    pub tenant_id: Uuid,
    pub warehouse_id: Uuid,
    pub quantity_before: Decimal,
    pub quantity_after: Decimal,
    pub reason: String,
    pub occurred_at: DateTime<Utc>,
}

impl StockAdjusted {
    pub fn new(adjustment: &StockAdjustment) -> Self {
        Self {
            product_id: adjustment.product_id,
            tenant_id: adjustment.tenant_id,
            warehouse_id: adjustment.warehouse_id,
            quantity_before: adjustment.quantity_before,
            quantity_after: adjustment.quantity_after,
            reason: adjustment.reason.clone(),
            occurred_at: Utc::now(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StockReserved {
    pub reservation_id: Uuid,
    pub product_id: Uuid,
    pub tenant_id: Uuid,
    pub warehouse_id: Uuid,
    pub quantity: Decimal,
    pub occurred_at: DateTime<Utc>,
}

impl StockReserved {
    pub fn new(reservation: &StockReservation) -> Self {
        Self {
            reservation_id: reservation.id,
            product_id: reservation.product_id,
            tenant_id: reservation.tenant_id,
            warehouse_id: reservation.warehouse_id,
            quantity: reservation.quantity,
            occurred_at: Utc::now(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StockReleased {
    pub reservation_id: Uuid,
    pub product_id: Uuid,
    pub tenant_id: Uuid,
    pub quantity: Decimal,
    pub occurred_at: DateTime<Utc>,
}

impl StockReleased {
    pub fn new(reservation: &StockReservation) -> Self {
        Self {
            reservation_id: reservation.id,
            product_id: reservation.product_id,
            tenant_id: reservation.tenant_id,
            quantity: reservation.quantity,
            occurred_at: Utc::now(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MovementCompleted {
    pub movement_id: Uuid,
    pub tenant_id: Uuid,
    pub product_id: Uuid,
    pub movement_type: MovementType,
    pub quantity: Decimal,
    pub occurred_at: DateTime<Utc>,
}

impl MovementCompleted {
    pub fn new(movement: &StockMovement) -> Self {
        Self {
            movement_id: movement.id,
            tenant_id: movement.tenant_id,
            product_id: movement.product_id,
            movement_type: movement.movement_type.clone(),
            quantity: movement.quantity,
            occurred_at: Utc::now(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdjustmentApproved {
    pub adjustment_id: Uuid,
    pub tenant_id: Uuid,
    pub product_id: Uuid,
    pub difference: Decimal,
    pub occurred_at: DateTime<Utc>,
}

impl AdjustmentApproved {
    pub fn new(adjustment: &StockAdjustment) -> Self {
        Self {
            adjustment_id: adjustment.id,
            tenant_id: adjustment.tenant_id,
            product_id: adjustment.product_id,
            difference: adjustment.difference(),
            occurred_at: Utc::now(),
        }
    }
}
