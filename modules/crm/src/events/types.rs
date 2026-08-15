use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::domain::*;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LeadCreated {
    pub lead_id: Uuid,
    pub tenant_id: Uuid,
    pub contact_id: Uuid,
    pub source: LeadSource,
    pub occurred_at: DateTime<Utc>,
}

impl LeadCreated {
    pub fn new(lead: &Lead) -> Self {
        Self {
            lead_id: lead.id,
            tenant_id: lead.tenant_id,
            contact_id: lead.contact_id,
            source: lead.source.clone(),
            occurred_at: Utc::now(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LeadConverted {
    pub lead_id: Uuid,
    pub tenant_id: Uuid,
    pub contact_id: Uuid,
    pub opportunity_id: Uuid,
    pub occurred_at: DateTime<Utc>,
}

impl LeadConverted {
    pub fn new(lead: &Lead, opportunity_id: Uuid) -> Self {
        Self {
            lead_id: lead.id,
            tenant_id: lead.tenant_id,
            contact_id: lead.contact_id,
            opportunity_id,
            occurred_at: Utc::now(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpportunityCreated {
    pub opportunity_id: Uuid,
    pub tenant_id: Uuid,
    pub contact_id: Uuid,
    pub name: String,
    pub value: Decimal,
    pub occurred_at: DateTime<Utc>,
}

impl OpportunityCreated {
    pub fn new(opportunity: &Opportunity) -> Self {
        Self {
            opportunity_id: opportunity.id,
            tenant_id: opportunity.tenant_id,
            contact_id: opportunity.contact_id,
            name: opportunity.name.clone(),
            value: opportunity.value,
            occurred_at: Utc::now(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpportunityStageChanged {
    pub opportunity_id: Uuid,
    pub tenant_id: Uuid,
    pub previous_stage: OpportunityStage,
    pub new_stage: OpportunityStage,
    pub occurred_at: DateTime<Utc>,
}

impl OpportunityStageChanged {
    pub fn new(opportunity_id: Uuid, tenant_id: Uuid, previous_stage: OpportunityStage, new_stage: OpportunityStage) -> Self {
        Self {
            opportunity_id,
            tenant_id,
            previous_stage,
            new_stage,
            occurred_at: Utc::now(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActivityCompleted {
    pub activity_id: Uuid,
    pub tenant_id: Uuid,
    pub activity_type: ActivityType,
    pub occurred_at: DateTime<Utc>,
}

impl ActivityCompleted {
    pub fn new(activity: &Activity) -> Self {
        Self {
            activity_id: activity.id,
            tenant_id: activity.tenant_id,
            activity_type: activity.activity_type.clone(),
            occurred_at: Utc::now(),
        }
    }
}
