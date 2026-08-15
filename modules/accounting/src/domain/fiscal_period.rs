use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum FiscalPeriodStatus {
    Open,
    Closed,
    Locked,
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct FiscalPeriod {
    pub id: Uuid,
    pub tenant_id: Uuid,
    #[validate(length(min = 1, max = 255))]
    pub name: String,
    pub start_date: chrono::NaiveDate,
    pub end_date: chrono::NaiveDate,
    pub status: FiscalPeriodStatus,
    #[validate(length(min = 1, max = 10))]
    pub fiscal_year: String,
}

impl FiscalPeriod {
    pub fn new(
        tenant_id: Uuid,
        name: String,
        start_date: chrono::NaiveDate,
        end_date: chrono::NaiveDate,
        fiscal_year: String,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            tenant_id,
            name,
            start_date,
            end_date,
            status: FiscalPeriodStatus::Open,
            fiscal_year,
        }
    }

    pub fn contains_date(&self, date: chrono::NaiveDate) -> bool {
        date >= self.start_date && date <= self.end_date
    }

    pub fn close(&mut self) -> Result<(), String> {
        if self.status != FiscalPeriodStatus::Open {
            return Err("Only open periods can be closed".to_string());
        }
        self.status = FiscalPeriodStatus::Closed;
        Ok(())
    }

    pub fn lock(&mut self) -> Result<(), String> {
        if self.status == FiscalPeriodStatus::Locked {
            return Err("Period is already locked".to_string());
        }
        self.status = FiscalPeriodStatus::Locked;
        Ok(())
    }
}
