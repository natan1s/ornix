use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::domain::*;

// ── Contact Queries ──

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetContactQuery {
    pub contact_id: Uuid,
    pub tenant_id: Uuid,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListContactsQuery {
    pub tenant_id: Uuid,
    pub company: Option<String>,
    pub is_active: Option<bool>,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContactQueryResult {
    pub id: Uuid,
    pub first_name: String,
    pub last_name: String,
    pub full_name: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub company: Option<String>,
    pub position: Option<String>,
    pub is_active: bool,
}

impl From<Contact> for ContactQueryResult {
    fn from(c: Contact) -> Self {
        Self {
            id: c.id,
            first_name: c.first_name.clone(),
            last_name: c.last_name.clone(),
            full_name: c.full_name(),
            email: c.email,
            phone: c.phone,
            company: c.company,
            position: c.position,
            is_active: c.is_active,
        }
    }
}

// ── Lead Queries ──

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetLeadQuery {
    pub lead_id: Uuid,
    pub tenant_id: Uuid,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListLeadsQuery {
    pub tenant_id: Uuid,
    pub status: Option<LeadStatus>,
    pub source: Option<LeadSource>,
    pub assigned_to: Option<Uuid>,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
}

// ── Opportunity Queries ──

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetOpportunityQuery {
    pub opportunity_id: Uuid,
    pub tenant_id: Uuid,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListOpportunitiesQuery {
    pub tenant_id: Uuid,
    pub stage: Option<OpportunityStage>,
    pub contact_id: Option<Uuid>,
    pub assigned_to: Option<Uuid>,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpportunityQueryResult {
    pub id: Uuid,
    pub contact_id: Uuid,
    pub name: String,
    pub stage: OpportunityStage,
    pub value: Decimal,
    pub probability: Decimal,
    pub weighted_value: Decimal,
    pub expected_close_date: Option<chrono::NaiveDate>,
    pub assigned_to: Option<Uuid>,
}

impl From<Opportunity> for OpportunityQueryResult {
    fn from(o: Opportunity) -> Self {
        let weighted_value = o.weighted_value();
        Self {
            id: o.id,
            contact_id: o.contact_id,
            name: o.name,
            stage: o.stage,
            value: o.value,
            probability: o.probability,
            weighted_value,
            expected_close_date: o.expected_close_date,
            assigned_to: o.assigned_to,
        }
    }
}

// ── Activity Queries ──

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListActivitiesQuery {
    pub tenant_id: Uuid,
    pub contact_id: Option<Uuid>,
    pub opportunity_id: Option<Uuid>,
    pub activity_type: Option<ActivityType>,
    pub status: Option<ActivityStatus>,
    pub assigned_to: Option<Uuid>,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
}
