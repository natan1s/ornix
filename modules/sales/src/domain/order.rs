use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SalesOrderStatus {
    Draft,
    Confirmed,
    Processing,
    Shipped,
    Delivered,
    Cancelled,
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct SalesOrder {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub customer_id: Uuid,
    pub order_date: chrono::NaiveDate,
    pub delivery_date: Option<chrono::NaiveDate>,
    pub status: SalesOrderStatus,
    pub total_amount: Decimal,
    pub currency: String,
    pub lines: Vec<SalesOrderLine>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct SalesOrderLine {
    pub id: Uuid,
    pub order_id: Uuid,
    pub product_id: Option<Uuid>,
    pub description: String,
    pub quantity: Decimal,
    pub unit_price: Decimal,
    pub discount: Decimal,
    pub line_total: Decimal,
    pub quantity_delivered: Decimal,
    pub quantity_invoiced: Decimal,
}

impl SalesOrder {
    pub fn new(
        tenant_id: Uuid,
        customer_id: Uuid,
        order_date: chrono::NaiveDate,
        currency: String,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            tenant_id,
            customer_id,
            order_date,
            delivery_date: None,
            status: SalesOrderStatus::Draft,
            total_amount: Decimal::ZERO,
            currency,
            lines: Vec::new(),
        }
    }

    pub fn add_line(&mut self, line: SalesOrderLine) {
        self.lines.push(line);
        self.recalculate_total();
    }

    pub fn confirm(&mut self) -> Result<(), String> {
        if self.status != SalesOrderStatus::Draft {
            return Err("Only draft orders can be confirmed".to_string());
        }
        if self.lines.is_empty() {
            return Err("Order must have at least one line".to_string());
        }
        self.status = SalesOrderStatus::Confirmed;
        Ok(())
    }

    pub fn start_processing(&mut self) -> Result<(), String> {
        if self.status != SalesOrderStatus::Confirmed {
            return Err("Only confirmed orders can be processed".to_string());
        }
        self.status = SalesOrderStatus::Processing;
        Ok(())
    }

    pub fn mark_shipped(&mut self) -> Result<(), String> {
        if self.status != SalesOrderStatus::Processing {
            return Err("Only processing orders can be shipped".to_string());
        }
        self.status = SalesOrderStatus::Shipped;
        Ok(())
    }

    pub fn mark_delivered(&mut self) -> Result<(), String> {
        if self.status != SalesOrderStatus::Shipped {
            return Err("Only shipped orders can be delivered".to_string());
        }
        self.status = SalesOrderStatus::Delivered;
        Ok(())
    }

    pub fn cancel(&mut self) -> Result<(), String> {
        if matches!(self.status, SalesOrderStatus::Shipped | SalesOrderStatus::Delivered) {
            return Err("Cannot cancel shipped or delivered orders".to_string());
        }
        self.status = SalesOrderStatus::Cancelled;
        Ok(())
    }

    pub fn is_fully_delivered(&self) -> bool {
        self.lines.iter().all(|l| l.quantity_delivered >= l.quantity)
    }

    pub fn is_fully_invoiced(&self) -> bool {
        self.lines.iter().all(|l| l.quantity_invoiced >= l.quantity)
    }

    fn recalculate_total(&mut self) {
        self.total_amount = self.lines.iter().map(|l| l.line_total).sum();
    }
}

impl SalesOrderLine {
    pub fn new(
        order_id: Uuid,
        product_id: Option<Uuid>,
        description: String,
        quantity: Decimal,
        unit_price: Decimal,
        discount: Decimal,
    ) -> Self {
        let line_total = (quantity * unit_price) - discount;
        Self {
            id: Uuid::new_v4(),
            order_id,
            product_id,
            description,
            quantity,
            unit_price,
            discount,
            line_total,
            quantity_delivered: Decimal::ZERO,
            quantity_invoiced: Decimal::ZERO,
        }
    }

    pub fn remaining_to_deliver(&self) -> Decimal {
        self.quantity - self.quantity_delivered
    }

    pub fn remaining_to_invoice(&self) -> Decimal {
        self.quantity - self.quantity_invoiced
    }
}
