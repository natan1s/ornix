use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

use crate::domain::*;

// ── Contact Commands ──

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct CreateContactCommand {
    pub tenant_id: Uuid,
    #[validate(length(min = 1, max = 100))]
    pub first_name: String,
    #[validate(length(min = 1, max = 100))]
    pub last_name: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub company: Option<String>,
    pub position: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct UpdateContactCommand {
    pub contact_id: Uuid,
    pub tenant_id: Uuid,
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub company: Option<String>,
    pub position: Option<String>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeleteContactCommand {
    pub contact_id: Uuid,
    pub tenant_id: Uuid,
}

// ── Lead Commands ──

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateLeadCommand {
    pub tenant_id: Uuid,
    pub contact_id: Uuid,
    pub source: LeadSource,
    pub estimated_value: Option<Decimal>,
    pub assigned_to: Option<Uuid>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContactLeadCommand {
    pub lead_id: Uuid,
    pub tenant_id: Uuid,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QualifyLeadCommand {
    pub lead_id: Uuid,
    pub tenant_id: Uuid,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DisqualifyLeadCommand {
    pub lead_id: Uuid,
    pub tenant_id: Uuid,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConvertLeadCommand {
    pub lead_id: Uuid,
    pub tenant_id: Uuid,
    pub opportunity_name: String,
}

// ── Opportunity Commands ──

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateOpportunityCommand {
    pub tenant_id: Uuid,
    pub contact_id: Uuid,
    pub lead_id: Option<Uuid>,
    pub name: String,
    pub value: Decimal,
    pub expected_close_date: Option<NaiveDate>,
    pub assigned_to: Option<Uuid>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdvanceOpportunityStageCommand {
    pub opportunity_id: Uuid,
    pub tenant_id: Uuid,
    pub new_stage: OpportunityStage,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CloseOpportunityWonCommand {
    pub opportunity_id: Uuid,
    pub tenant_id: Uuid,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CloseOpportunityLostCommand {
    pub opportunity_id: Uuid,
    pub tenant_id: Uuid,
}

// ── Activity Commands ──

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct CreateActivityCommand {
    pub tenant_id: Uuid,
    pub contact_id: Option<Uuid>,
    pub opportunity_id: Option<Uuid>,
    pub activity_type: ActivityType,
    #[validate(length(min = 1, max = 255))]
    pub subject: String,
    pub description: Option<String>,
    pub due_date: Option<NaiveDate>,
    pub assigned_to: Option<Uuid>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompleteActivityCommand {
    pub activity_id: Uuid,
    pub tenant_id: Uuid,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CancelActivityCommand {
    pub activity_id: Uuid,
    pub tenant_id: Uuid,
}
