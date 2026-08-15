use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum LeadSource {
    Website,
    Referral,
    Cold,
    Event,
    Other,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum LeadStatus {
    New,
    Contacted,
    Qualified,
    Unqualified,
    Converted,
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct Lead {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub contact_id: Uuid,
    pub source: LeadSource,
    pub status: LeadStatus,
    pub estimated_value: Decimal,
    pub assigned_to: Option<Uuid>,
}

impl Lead {
    pub fn new(tenant_id: Uuid, contact_id: Uuid, source: LeadSource) -> Self {
        Self {
            id: Uuid::new_v4(),
            tenant_id,
            contact_id,
            source,
            status: LeadStatus::New,
            estimated_value: Decimal::ZERO,
            assigned_to: None,
        }
    }

    pub fn with_estimated_value(mut self, value: Decimal) -> Self {
        self.estimated_value = value;
        self
    }

    pub fn assign_to(mut self, user_id: Uuid) -> Self {
        self.assigned_to = Some(user_id);
        self
    }

    pub fn mark_contacted(&mut self) -> Result<(), String> {
        if self.status != LeadStatus::New {
            return Err("Only new leads can be marked as contacted".to_string());
        }
        self.status = LeadStatus::Contacted;
        Ok(())
    }

    pub fn qualify(&mut self) -> Result<(), String> {
        if self.status != LeadStatus::Contacted {
            return Err("Only contacted leads can be qualified".to_string());
        }
        self.status = LeadStatus::Qualified;
        Ok(())
    }

    pub fn disqualify(&mut self) -> Result<(), String> {
        if matches!(self.status, LeadStatus::Converted) {
            return Err("Cannot disqualify a converted lead".to_string());
        }
        self.status = LeadStatus::Unqualified;
        Ok(())
    }

    pub fn convert(&mut self) -> Result<(), String> {
        if self.status != LeadStatus::Qualified {
            return Err("Only qualified leads can be converted".to_string());
        }
        self.status = LeadStatus::Converted;
        Ok(())
    }

    pub fn is_active(&self) -> bool {
        !matches!(self.status, LeadStatus::Unqualified | LeadStatus::Converted)
    }
}
