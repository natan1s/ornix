use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

// ── Supplier Commands ──

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct CreateSupplierCommand {
    pub tenant_id: Uuid,
    #[validate(length(min = 1, max = 255))]
    pub name: String,
    #[validate(length(min = 1, max = 20))]
    pub code: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub address: Option<String>,
    pub payment_terms: Option<i32>,
    pub lead_time_days: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct UpdateSupplierCommand {
    pub supplier_id: Uuid,
    pub tenant_id: Uuid,
    pub name: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub address: Option<String>,
    pub payment_terms: Option<i32>,
    pub is_active: Option<bool>,
    pub lead_time_days: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeleteSupplierCommand {
    pub supplier_id: Uuid,
    pub tenant_id: Uuid,
}

// ── Purchase Order Commands ──

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreatePurchaseOrderCommand {
    pub tenant_id: Uuid,
    pub supplier_id: Uuid,
    pub order_date: NaiveDate,
    pub expected_delivery_date: Option<NaiveDate>,
    pub currency: String,
    pub lines: Vec<CreatePurchaseOrderLineCommand>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreatePurchaseOrderLineCommand {
    pub product_id: Option<Uuid>,
    pub description: String,
    pub quantity: Decimal,
    pub unit_price: Decimal,
    pub discount: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubmitPurchaseOrderCommand {
    pub order_id: Uuid,
    pub tenant_id: Uuid,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApprovePurchaseOrderCommand {
    pub order_id: Uuid,
    pub tenant_id: Uuid,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CancelPurchaseOrderCommand {
    pub order_id: Uuid,
    pub tenant_id: Uuid,
}

// ── Goods Receipt Commands ──

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateGoodsReceiptCommand {
    pub tenant_id: Uuid,
    pub purchase_order_id: Uuid,
    pub received_date: NaiveDate,
    pub lines: Vec<CreateGoodsReceiptLineCommand>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateGoodsReceiptLineCommand {
    pub purchase_order_line_id: Uuid,
    pub product_id: Option<Uuid>,
    pub description: String,
    pub quantity_ordered: Decimal,
    pub quantity_received: Decimal,
}

// ── Purchase Invoice Commands ──

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreatePurchaseInvoiceCommand {
    pub tenant_id: Uuid,
    pub supplier_id: Uuid,
    pub purchase_order_id: Option<Uuid>,
    pub invoice_date: NaiveDate,
    pub due_date: NaiveDate,
    pub subtotal: Decimal,
    pub tax_amount: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApprovePurchaseInvoiceCommand {
    pub invoice_id: Uuid,
    pub tenant_id: Uuid,
}
