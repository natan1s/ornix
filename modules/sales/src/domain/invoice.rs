use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum InvoiceStatus {
    Draft,
    Sent,
    Paid,
    PartiallyPaid,
    Overdue,
    Voided,
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct Invoice {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub customer_id: Uuid,
    pub order_id: Option<Uuid>,
    pub invoice_date: chrono::NaiveDate,
    pub due_date: chrono::NaiveDate,
    pub status: InvoiceStatus,
    pub subtotal: Decimal,
    pub tax_amount: Decimal,
    pub total_amount: Decimal,
    pub currency: String,
    pub lines: Vec<InvoiceLine>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InvoiceLine {
    pub id: Uuid,
    pub invoice_id: Uuid,
    pub product_id: Option<Uuid>,
    pub description: String,
    pub quantity: Decimal,
    pub unit_price: Decimal,
    pub discount: Decimal,
    pub tax_rate: Decimal,
    pub line_total: Decimal,
    pub line_tax: Decimal,
}

impl Invoice {
    pub fn new(
        tenant_id: Uuid,
        customer_id: Uuid,
        order_id: Option<Uuid>,
        invoice_date: chrono::NaiveDate,
        due_date: chrono::NaiveDate,
        currency: String,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            tenant_id,
            customer_id,
            order_id,
            invoice_date,
            due_date,
            status: InvoiceStatus::Draft,
            subtotal: Decimal::ZERO,
            tax_amount: Decimal::ZERO,
            total_amount: Decimal::ZERO,
            currency,
            lines: Vec::new(),
        }
    }

    pub fn add_line(&mut self, line: InvoiceLine) {
        self.lines.push(line);
        self.recalculate_totals();
    }

    pub fn send(&mut self) -> Result<(), String> {
        if self.status != InvoiceStatus::Draft {
            return Err("Only draft invoices can be sent".to_string());
        }
        self.status = InvoiceStatus::Sent;
        Ok(())
    }

    pub fn mark_paid(&mut self) -> Result<(), String> {
        if self.status != InvoiceStatus::Sent
            && self.status != InvoiceStatus::PartiallyPaid
            && self.status != InvoiceStatus::Overdue
        {
            return Err("Invoice cannot be marked as paid from current status".to_string());
        }
        self.status = InvoiceStatus::Paid;
        Ok(())
    }

    pub fn mark_partially_paid(&mut self) -> Result<(), String> {
        if self.status != InvoiceStatus::Sent && self.status != InvoiceStatus::Overdue {
            return Err("Invoice cannot be partially paid from current status".to_string());
        }
        self.status = InvoiceStatus::PartiallyPaid;
        Ok(())
    }

    pub fn void(&mut self) -> Result<(), String> {
        if self.status == InvoiceStatus::Paid {
            return Err("Cannot void a paid invoice".to_string());
        }
        self.status = InvoiceStatus::Voided;
        Ok(())
    }

    pub fn is_overdue(&self) -> bool {
        chrono::Local::now().date_naive() > self.due_date
            && !matches!(self.status, InvoiceStatus::Paid | InvoiceStatus::Voided)
    }

    fn recalculate_totals(&mut self) {
        self.subtotal = self.lines.iter().map(|l| l.line_total).sum();
        self.tax_amount = self.lines.iter().map(|l| l.line_tax).sum();
        self.total_amount = self.subtotal + self.tax_amount;
    }
}

impl InvoiceLine {
    pub fn new(
        invoice_id: Uuid,
        product_id: Option<Uuid>,
        description: String,
        quantity: Decimal,
        unit_price: Decimal,
        discount: Decimal,
        tax_rate: Decimal,
    ) -> Self {
        let line_total = (quantity * unit_price) - discount;
        let line_tax = line_total * tax_rate / rust_decimal::Decimal::ONE_HUNDRED;
        Self {
            id: Uuid::new_v4(),
            invoice_id,
            product_id,
            description,
            quantity,
            unit_price,
            discount,
            tax_rate,
            line_total,
            line_tax,
        }
    }
}
