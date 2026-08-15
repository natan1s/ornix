use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum GoodsReceiptStatus {
    Pending,
    Partial,
    Complete,
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct GoodsReceipt {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub purchase_order_id: Uuid,
    pub received_date: chrono::NaiveDate,
    pub status: GoodsReceiptStatus,
    pub lines: Vec<GoodsReceiptLine>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GoodsReceiptLine {
    pub id: Uuid,
    pub receipt_id: Uuid,
    pub purchase_order_line_id: Uuid,
    pub product_id: Option<Uuid>,
    pub description: String,
    pub quantity_ordered: Decimal,
    pub quantity_received: Decimal,
}

impl GoodsReceipt {
    pub fn new(
        tenant_id: Uuid,
        purchase_order_id: Uuid,
        received_date: chrono::NaiveDate,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            tenant_id,
            purchase_order_id,
            received_date,
            status: GoodsReceiptStatus::Pending,
            lines: Vec::new(),
        }
    }

    pub fn add_line(&mut self, line: GoodsReceiptLine) {
        self.lines.push(line);
        self.update_status();
    }

    pub fn is_complete(&self) -> bool {
        self.lines.iter().all(|l| l.quantity_received >= l.quantity_ordered)
    }

    fn update_status(&mut self) {
        if self.lines.is_empty() {
            self.status = GoodsReceiptStatus::Pending;
        } else if self.is_complete() {
            self.status = GoodsReceiptStatus::Complete;
        } else {
            self.status = GoodsReceiptStatus::Partial;
        }
    }
}

impl GoodsReceiptLine {
    pub fn new(
        receipt_id: Uuid,
        purchase_order_line_id: Uuid,
        product_id: Option<Uuid>,
        description: String,
        quantity_ordered: Decimal,
        quantity_received: Decimal,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            receipt_id,
            purchase_order_line_id,
            product_id,
            description,
            quantity_ordered,
            quantity_received,
        }
    }
}
