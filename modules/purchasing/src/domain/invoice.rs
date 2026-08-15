use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PurchaseInvoiceStatus {
    Draft,
    Submitted,
    Approved,
    Paid,
    Disputed,
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct PurchaseInvoice {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub supplier_id: Uuid,
    pub purchase_order_id: Option<Uuid>,
    pub invoice_date: chrono::NaiveDate,
    pub due_date: chrono::NaiveDate,
    pub status: PurchaseInvoiceStatus,
    pub subtotal: Decimal,
    pub tax_amount: Decimal,
    pub total_amount: Decimal,
}

impl PurchaseInvoice {
    pub fn new(
        tenant_id: Uuid,
        supplier_id: Uuid,
        purchase_order_id: Option<Uuid>,
        invoice_date: chrono::NaiveDate,
        due_date: chrono::NaiveDate,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            tenant_id,
            supplier_id,
            purchase_order_id,
            invoice_date,
            due_date,
            status: PurchaseInvoiceStatus::Draft,
            subtotal: Decimal::ZERO,
            tax_amount: Decimal::ZERO,
            total_amount: Decimal::ZERO,
        }
    }

    pub fn set_totals(&mut self, subtotal: Decimal, tax_amount: Decimal) {
        self.subtotal = subtotal;
        self.tax_amount = tax_amount;
        self.total_amount = subtotal + tax_amount;
    }

    pub fn submit(&mut self) -> Result<(), String> {
        if self.status != PurchaseInvoiceStatus::Draft {
            return Err("Only draft invoices can be submitted".to_string());
        }
        self.status = PurchaseInvoiceStatus::Submitted;
        Ok(())
    }

    pub fn approve(&mut self) -> Result<(), String> {
        if self.status != PurchaseInvoiceStatus::Submitted {
            return Err("Only submitted invoices can be approved".to_string());
        }
        self.status = PurchaseInvoiceStatus::Approved;
        Ok(())
    }

    pub fn mark_paid(&mut self) -> Result<(), String> {
        if self.status != PurchaseInvoiceStatus::Approved {
            return Err("Only approved invoices can be marked as paid".to_string());
        }
        self.status = PurchaseInvoiceStatus::Paid;
        Ok(())
    }

    pub fn dispute(&mut self) -> Result<(), String> {
        if matches!(self.status, PurchaseInvoiceStatus::Paid) {
            return Err("Cannot dispute a paid invoice".to_string());
        }
        self.status = PurchaseInvoiceStatus::Disputed;
        Ok(())
    }
}
