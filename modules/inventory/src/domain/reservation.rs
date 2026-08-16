use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ReservationStatus {
    Pending,
    Confirmed,
    Released,
    Cancelled,
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct StockReservation {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub product_id: Uuid,
    pub warehouse_id: Uuid,
    pub quantity: Decimal,
    pub reference_type: Option<String>,
    pub reference_id: Option<Uuid>,
    pub status: ReservationStatus,
    pub expires_at: Option<DateTime<Utc>>,
}

impl StockReservation {
    pub fn new(
        tenant_id: Uuid,
        product_id: Uuid,
        warehouse_id: Uuid,
        quantity: Decimal,
        expires_at: Option<DateTime<Utc>>,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            tenant_id,
            product_id,
            warehouse_id,
            quantity,
            reference_type: None,
            reference_id: None,
            status: ReservationStatus::Pending,
            expires_at,
        }
    }

    pub fn with_reference(mut self, reference_type: String, reference_id: Uuid) -> Self {
        self.reference_type = Some(reference_type);
        self.reference_id = Some(reference_id);
        self
    }

    pub fn confirm(&mut self) -> Result<(), String> {
        if self.status != ReservationStatus::Pending {
            return Err("Only pending reservations can be confirmed".to_string());
        }
        self.status = ReservationStatus::Confirmed;
        Ok(())
    }

    pub fn release(&mut self) -> Result<(), String> {
        if self.status != ReservationStatus::Confirmed && self.status != ReservationStatus::Pending
        {
            return Err("Only pending or confirmed reservations can be released".to_string());
        }
        self.status = ReservationStatus::Released;
        Ok(())
    }

    pub fn cancel(&mut self) -> Result<(), String> {
        if self.status == ReservationStatus::Released || self.status == ReservationStatus::Cancelled
        {
            return Err("Cannot cancel a released or already cancelled reservation".to_string());
        }
        self.status = ReservationStatus::Cancelled;
        Ok(())
    }

    pub fn is_expired(&self) -> bool {
        self.expires_at.is_some_and(|expires| Utc::now() > expires)
    }
}
