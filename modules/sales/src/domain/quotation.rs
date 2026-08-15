use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum QuotationStatus {
    Draft,
    Sent,
    Accepted,
    Rejected,
    Expired,
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct Quotation {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub customer_id: Uuid,
    pub quotation_date: chrono::NaiveDate,
    pub valid_until: chrono::NaiveDate,
    pub status: QuotationStatus,
    pub total_amount: Decimal,
    pub currency: String,
    pub lines: Vec<QuotationLine>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct QuotationLine {
    pub id: Uuid,
    pub quotation_id: Uuid,
    pub product_id: Option<Uuid>,
    pub description: String,
    pub quantity: Decimal,
    pub unit_price: Decimal,
    pub discount: Decimal,
    pub line_total: Decimal,
}

impl Quotation {
    pub fn new(
        tenant_id: Uuid,
        customer_id: Uuid,
        quotation_date: chrono::NaiveDate,
        valid_until: chrono::NaiveDate,
        currency: String,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            tenant_id,
            customer_id,
            quotation_date,
            valid_until,
            status: QuotationStatus::Draft,
            total_amount: Decimal::ZERO,
            currency,
            lines: Vec::new(),
        }
    }

    pub fn add_line(&mut self, line: QuotationLine) {
        self.lines.push(line);
        self.recalculate_total();
    }

    pub fn send(&mut self) -> Result<(), String> {
        if self.status != QuotationStatus::Draft {
            return Err("Only draft quotations can be sent".to_string());
        }
        self.status = QuotationStatus::Sent;
        Ok(())
    }

    pub fn accept(&mut self) -> Result<(), String> {
        if self.status != QuotationStatus::Sent {
            return Err("Only sent quotations can be accepted".to_string());
        }
        self.status = QuotationStatus::Accepted;
        Ok(())
    }

    pub fn reject(&mut self) -> Result<(), String> {
        if self.status != QuotationStatus::Sent {
            return Err("Only sent quotations can be rejected".to_string());
        }
        self.status = QuotationStatus::Rejected;
        Ok(())
    }

    pub fn is_expired(&self) -> bool {
        chrono::Local::now().date_naive() > self.valid_until
    }

    fn recalculate_total(&mut self) {
        self.total_amount = self.lines.iter().map(|l| l.line_total).sum();
    }
}

impl QuotationLine {
    pub fn new(
        quotation_id: Uuid,
        product_id: Option<Uuid>,
        description: String,
        quantity: Decimal,
        unit_price: Decimal,
        discount: Decimal,
    ) -> Self {
        let line_total = (quantity * unit_price) - discount;
        Self {
            id: Uuid::new_v4(),
            quotation_id,
            product_id,
            description,
            quantity,
            unit_price,
            discount,
            line_total,
        }
    }
}
