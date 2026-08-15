use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::domain::*;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SupplierCreated {
    pub supplier_id: Uuid,
    pub tenant_id: Uuid,
    pub name: String,
    pub code: String,
    pub occurred_at: DateTime<Utc>,
}

impl SupplierCreated {
    pub fn new(supplier: &Supplier) -> Self {
        Self {
            supplier_id: supplier.id,
            tenant_id: supplier.tenant_id,
            name: supplier.name.clone(),
            code: supplier.code.clone(),
            occurred_at: Utc::now(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PurchaseOrderSubmitted {
    pub order_id: Uuid,
    pub tenant_id: Uuid,
    pub supplier_id: Uuid,
    pub total_amount: Decimal,
    pub occurred_at: DateTime<Utc>,
}

impl PurchaseOrderSubmitted {
    pub fn new(order: &PurchaseOrder) -> Self {
        Self {
            order_id: order.id,
            tenant_id: order.tenant_id,
            supplier_id: order.supplier_id,
            total_amount: order.total_amount,
            occurred_at: Utc::now(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GoodsReceived {
    pub receipt_id: Uuid,
    pub tenant_id: Uuid,
    pub purchase_order_id: Uuid,
    pub status: GoodsReceiptStatus,
    pub occurred_at: DateTime<Utc>,
}

impl GoodsReceived {
    pub fn new(receipt: &GoodsReceipt) -> Self {
        Self {
            receipt_id: receipt.id,
            tenant_id: receipt.tenant_id,
            purchase_order_id: receipt.purchase_order_id,
            status: receipt.status.clone(),
            occurred_at: Utc::now(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PurchaseInvoiceApproved {
    pub invoice_id: Uuid,
    pub tenant_id: Uuid,
    pub supplier_id: Uuid,
    pub total_amount: Decimal,
    pub occurred_at: DateTime<Utc>,
}

impl PurchaseInvoiceApproved {
    pub fn new(invoice: &PurchaseInvoice) -> Self {
        Self {
            invoice_id: invoice.id,
            tenant_id: invoice.tenant_id,
            supplier_id: invoice.supplier_id,
            total_amount: invoice.total_amount,
            occurred_at: Utc::now(),
        }
    }
}
