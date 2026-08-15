use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

use crate::domain::*;

// ── Product Commands ──

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct CreateProductCommand {
    pub tenant_id: Uuid,
    #[validate(length(min = 1, max = 255))]
    pub name: String,
    #[validate(length(min = 1, max = 50))]
    pub sku: String,
    pub description: Option<String>,
    pub product_type: ProductType,
    pub category_id: Option<Uuid>,
    pub unit_id: Option<Uuid>,
    pub barcode: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct UpdateProductCommand {
    pub product_id: Uuid,
    pub tenant_id: Uuid,
    pub name: Option<String>,
    pub description: Option<String>,
    pub category_id: Option<Option<Uuid>>,
    pub is_active: Option<bool>,
    pub barcode: Option<Option<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeleteProductCommand {
    pub product_id: Uuid,
    pub tenant_id: Uuid,
}

// ── Warehouse Commands ──

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct CreateWarehouseCommand {
    pub tenant_id: Uuid,
    #[validate(length(min = 1, max = 255))]
    pub name: String,
    #[validate(length(min = 1, max = 20))]
    pub code: String,
    pub address: Option<String>,
}

// ── Location Commands ──

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct CreateLocationCommand {
    pub tenant_id: Uuid,
    pub warehouse_id: Uuid,
    #[validate(length(min = 1, max = 20))]
    pub code: String,
    #[validate(length(min = 1, max = 255))]
    pub name: String,
    pub location_type: LocationType,
}

// ── Stock Movement Commands ──

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransferStockCommand {
    pub tenant_id: Uuid,
    pub product_id: Uuid,
    pub from_location_id: Uuid,
    pub to_location_id: Uuid,
    pub quantity: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReceiveStockCommand {
    pub tenant_id: Uuid,
    pub product_id: Uuid,
    pub to_location_id: Uuid,
    pub quantity: Decimal,
    pub reference_type: String,
    pub reference_id: Uuid,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IssueStockCommand {
    pub tenant_id: Uuid,
    pub product_id: Uuid,
    pub from_location_id: Uuid,
    pub quantity: Decimal,
    pub reference_type: String,
    pub reference_id: Uuid,
}

// ── Stock Reservation Commands ──

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReserveStockCommand {
    pub tenant_id: Uuid,
    pub product_id: Uuid,
    pub warehouse_id: Uuid,
    pub quantity: Decimal,
    pub reference_type: Option<String>,
    pub reference_id: Option<Uuid>,
    pub expires_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReleaseStockReservationCommand {
    pub reservation_id: Uuid,
    pub tenant_id: Uuid,
}

// ── Stock Adjustment Commands ──

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct CreateStockAdjustmentCommand {
    pub tenant_id: Uuid,
    pub product_id: Uuid,
    pub warehouse_id: Uuid,
    pub location_id: Uuid,
    pub quantity_after: Decimal,
    #[validate(length(min = 1, max = 1000))]
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApproveStockAdjustmentCommand {
    pub adjustment_id: Uuid,
    pub tenant_id: Uuid,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RejectStockAdjustmentCommand {
    pub adjustment_id: Uuid,
    pub tenant_id: Uuid,
}
