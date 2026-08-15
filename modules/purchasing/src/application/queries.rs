use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::domain::*;

// ── Supplier Queries ──

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetSupplierQuery {
    pub supplier_id: Uuid,
    pub tenant_id: Uuid,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListSuppliersQuery {
    pub tenant_id: Uuid,
    pub is_active: Option<bool>,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SupplierQueryResult {
    pub id: Uuid,
    pub name: String,
    pub code: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub payment_terms: Option<i32>,
    pub is_active: bool,
    pub lead_time_days: Option<i32>,
}

impl From<Supplier> for SupplierQueryResult {
    fn from(s: Supplier) -> Self {
        Self {
            id: s.id,
            name: s.name,
            code: s.code,
            email: s.email,
            phone: s.phone,
            payment_terms: s.payment_terms,
            is_active: s.is_active,
            lead_time_days: s.lead_time_days,
        }
    }
}

// ── Purchase Order Queries ──

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetPurchaseOrderQuery {
    pub order_id: Uuid,
    pub tenant_id: Uuid,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListPurchaseOrdersQuery {
    pub tenant_id: Uuid,
    pub supplier_id: Option<Uuid>,
    pub status: Option<PurchaseOrderStatus>,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
}

// ── Goods Receipt Queries ──

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListGoodsReceiptsQuery {
    pub tenant_id: Uuid,
    pub purchase_order_id: Option<Uuid>,
    pub status: Option<GoodsReceiptStatus>,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
}

// ── Purchase Invoice Queries ──

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetPurchaseInvoiceQuery {
    pub invoice_id: Uuid,
    pub tenant_id: Uuid,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListPurchaseInvoicesQuery {
    pub tenant_id: Uuid,
    pub supplier_id: Option<Uuid>,
    pub status: Option<PurchaseInvoiceStatus>,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PurchaseInvoiceQueryResult {
    pub id: Uuid,
    pub supplier_id: Uuid,
    pub purchase_order_id: Option<Uuid>,
    pub invoice_date: chrono::NaiveDate,
    pub due_date: chrono::NaiveDate,
    pub status: PurchaseInvoiceStatus,
    pub subtotal: Decimal,
    pub tax_amount: Decimal,
    pub total_amount: Decimal,
}
