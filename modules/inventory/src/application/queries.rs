use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::domain::*;

// ── Product Queries ──

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetProductQuery {
    pub product_id: Uuid,
    pub tenant_id: Uuid,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListProductsQuery {
    pub tenant_id: Uuid,
    pub product_type: Option<ProductType>,
    pub category_id: Option<Uuid>,
    pub is_active: Option<bool>,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProductQueryResult {
    pub id: Uuid,
    pub name: String,
    pub sku: String,
    pub description: Option<String>,
    pub product_type: ProductType,
    pub category_id: Option<Uuid>,
    pub is_active: bool,
    pub barcode: Option<String>,
}

impl From<Product> for ProductQueryResult {
    fn from(p: Product) -> Self {
        Self {
            id: p.id,
            name: p.name,
            sku: p.sku,
            description: p.description,
            product_type: p.product_type,
            category_id: p.category_id,
            is_active: p.is_active,
            barcode: p.barcode,
        }
    }
}

// ── Stock Queries ──

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetStockQuery {
    pub product_id: Uuid,
    pub warehouse_id: Uuid,
    pub tenant_id: Uuid,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListStockQuery {
    pub tenant_id: Uuid,
    pub warehouse_id: Option<Uuid>,
    pub product_id: Option<Uuid>,
    pub below_reorder_point: Option<bool>,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StockQueryResult {
    pub id: Uuid,
    pub product_id: Uuid,
    pub warehouse_id: Uuid,
    pub location_id: Uuid,
    pub quantity_on_hand: Decimal,
    pub quantity_reserved: Decimal,
    pub quantity_available: Decimal,
    pub reorder_point: Decimal,
    pub reorder_quantity: Decimal,
    pub needs_reorder: bool,
}

impl From<Stock> for StockQueryResult {
    fn from(s: Stock) -> Self {
        Self {
            id: s.id,
            product_id: s.product_id,
            warehouse_id: s.warehouse_id,
            location_id: s.location_id,
            quantity_on_hand: s.quantity_on_hand,
            quantity_reserved: s.quantity_reserved,
            quantity_available: s.quantity_available,
            reorder_point: s.reorder_point,
            reorder_quantity: s.reorder_quantity,
            needs_reorder: s.needs_reorder(),
        }
    }
}

// ── Warehouse Queries ──

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetWarehouseQuery {
    pub warehouse_id: Uuid,
    pub tenant_id: Uuid,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListWarehousesQuery {
    pub tenant_id: Uuid,
    pub is_active: Option<bool>,
}

// ── Movement Queries ──

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListStockMovementsQuery {
    pub tenant_id: Uuid,
    pub product_id: Option<Uuid>,
    pub warehouse_id: Option<Uuid>,
    pub movement_type: Option<MovementType>,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
}

// ── Adjustment Queries ──

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListStockAdjustmentsQuery {
    pub tenant_id: Uuid,
    pub status: Option<AdjustmentStatus>,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
}
