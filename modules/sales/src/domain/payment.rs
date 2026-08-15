use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PaymentMethod {
    Cash,
    BankTransfer,
    CreditCard,
    Check,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PaymentStatus {
    Pending,
    Completed,
    Failed,
    Refunded,
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct Payment {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub invoice_id: Uuid,
    pub amount: Decimal,
    pub payment_date: chrono::NaiveDate,
    pub payment_method: PaymentMethod,
    #[validate(length(max = 100))]
    pub reference: Option<String>,
    pub status: PaymentStatus,
}

impl Payment {
    pub fn new(
        tenant_id: Uuid,
        invoice_id: Uuid,
        amount: Decimal,
        payment_date: chrono::NaiveDate,
        payment_method: PaymentMethod,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            tenant_id,
            invoice_id,
            amount,
            payment_date,
            payment_method,
            reference: None,
            status: PaymentStatus::Pending,
        }
    }

    pub fn with_reference(mut self, reference: String) -> Self {
        self.reference = Some(reference);
        self
    }

    pub fn complete(&mut self) -> Result<(), String> {
        if self.status != PaymentStatus::Pending {
            return Err("Only pending payments can be completed".to_string());
        }
        self.status = PaymentStatus::Completed;
        Ok(())
    }

    pub fn fail(&mut self) -> Result<(), String> {
        if self.status != PaymentStatus::Pending {
            return Err("Only pending payments can be marked as failed".to_string());
        }
        self.status = PaymentStatus::Failed;
        Ok(())
    }

    pub fn refund(&mut self) -> Result<(), String> {
        if self.status != PaymentStatus::Completed {
            return Err("Only completed payments can be refunded".to_string());
        }
        self.status = PaymentStatus::Refunded;
        Ok(())
    }
}
