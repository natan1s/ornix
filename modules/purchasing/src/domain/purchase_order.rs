use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PurchaseOrderStatus {
    Draft,
    Submitted,
    Approved,
    Received,
    Cancelled,
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct PurchaseOrder {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub supplier_id: Uuid,
    pub order_date: chrono::NaiveDate,
    pub expected_delivery_date: Option<chrono::NaiveDate>,
    pub status: PurchaseOrderStatus,
    pub total_amount: Decimal,
    pub currency: String,
    pub lines: Vec<PurchaseOrderLine>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct PurchaseOrderLine {
    pub id: Uuid,
    pub order_id: Uuid,
    pub product_id: Option<Uuid>,
    pub description: String,
    pub quantity: Decimal,
    pub unit_price: Decimal,
    pub discount: Decimal,
    pub line_total: Decimal,
    pub quantity_received: Decimal,
}

impl PurchaseOrder {
    pub fn new(
        tenant_id: Uuid,
        supplier_id: Uuid,
        order_date: chrono::NaiveDate,
        currency: String,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            tenant_id,
            supplier_id,
            order_date,
            expected_delivery_date: None,
            status: PurchaseOrderStatus::Draft,
            total_amount: Decimal::ZERO,
            currency,
            lines: Vec::new(),
        }
    }

    pub fn add_line(&mut self, line: PurchaseOrderLine) {
        self.lines.push(line);
        self.recalculate_total();
    }

    pub fn submit(&mut self) -> Result<(), String> {
        if self.status != PurchaseOrderStatus::Draft {
            return Err("Only draft purchase orders can be submitted".to_string());
        }
        if self.lines.is_empty() {
            return Err("Purchase order must have at least one line".to_string());
        }
        self.status = PurchaseOrderStatus::Submitted;
        Ok(())
    }

    pub fn approve(&mut self) -> Result<(), String> {
        if self.status != PurchaseOrderStatus::Submitted {
            return Err("Only submitted purchase orders can be approved".to_string());
        }
        self.status = PurchaseOrderStatus::Approved;
        Ok(())
    }

    pub fn mark_received(&mut self) -> Result<(), String> {
        if self.status != PurchaseOrderStatus::Approved {
            return Err("Only approved purchase orders can be received".to_string());
        }
        self.status = PurchaseOrderStatus::Received;
        Ok(())
    }

    pub fn cancel(&mut self) -> Result<(), String> {
        if matches!(self.status, PurchaseOrderStatus::Received) {
            return Err("Cannot cancel a received purchase order".to_string());
        }
        self.status = PurchaseOrderStatus::Cancelled;
        Ok(())
    }

    pub fn is_fully_received(&self) -> bool {
        self.lines.iter().all(|l| l.quantity_received >= l.quantity)
    }

    fn recalculate_total(&mut self) {
        self.total_amount = self.lines.iter().map(|l| l.line_total).sum();
    }
}

impl PurchaseOrderLine {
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
            quantity_received: Decimal::ZERO,
        }
    }

    pub fn remaining_to_receive(&self) -> Decimal {
        self.quantity - self.quantity_received
    }
}
