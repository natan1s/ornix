use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum OpportunityStage {
    Prospecting,
    Qualification,
    Proposal,
    Negotiation,
    ClosedWon,
    ClosedLost,
}

impl OpportunityStage {
    pub fn probability(&self) -> Decimal {
        match self {
            OpportunityStage::Prospecting => Decimal::new(10, 0),
            OpportunityStage::Qualification => Decimal::new(25, 0),
            OpportunityStage::Proposal => Decimal::new(50, 0),
            OpportunityStage::Negotiation => Decimal::new(75, 0),
            OpportunityStage::ClosedWon => Decimal::new(100, 0),
            OpportunityStage::ClosedLost => Decimal::ZERO,
        }
    }

    pub fn is_closed(&self) -> bool {
        matches!(self, OpportunityStage::ClosedWon | OpportunityStage::ClosedLost)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct Opportunity {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub lead_id: Option<Uuid>,
    pub contact_id: Uuid,
    #[validate(length(min = 1, max = 255))]
    pub name: String,
    pub stage: OpportunityStage,
    pub value: Decimal,
    pub probability: Decimal,
    pub expected_close_date: Option<NaiveDate>,
    pub assigned_to: Option<Uuid>,
}

impl Opportunity {
    pub fn new(tenant_id: Uuid, contact_id: Uuid, name: String, value: Decimal) -> Self {
        Self {
            id: Uuid::new_v4(),
            tenant_id,
            lead_id: None,
            contact_id,
            name,
            stage: OpportunityStage::Prospecting,
            value,
            probability: OpportunityStage::Prospecting.probability(),
            expected_close_date: None,
            assigned_to: None,
        }
    }

    pub fn from_lead(mut self, lead_id: Uuid) -> Self {
        self.lead_id = Some(lead_id);
        self
    }

    pub fn with_expected_close_date(mut self, date: NaiveDate) -> Self {
        self.expected_close_date = Some(date);
        self
    }

    pub fn assign_to(mut self, user_id: Uuid) -> Self {
        self.assigned_to = Some(user_id);
        self
    }

    pub fn advance_stage(&mut self, new_stage: OpportunityStage) -> Result<(), String> {
        if self.stage.is_closed() {
            return Err("Cannot change stage of a closed opportunity".to_string());
        }
        if new_stage.is_closed() {
            return Err("Use close_won() or close_lost() to close an opportunity".to_string());
        }
        self.probability = new_stage.probability();
        self.stage = new_stage;
        Ok(())
    }

    pub fn close_won(&mut self) -> Result<(), String> {
        if self.stage.is_closed() {
            return Err("Opportunity is already closed".to_string());
        }
        self.stage = OpportunityStage::ClosedWon;
        self.probability = Decimal::new(100, 0);
        Ok(())
    }

    pub fn close_lost(&mut self) -> Result<(), String> {
        if self.stage.is_closed() {
            return Err("Opportunity is already closed".to_string());
        }
        self.stage = OpportunityStage::ClosedLost;
        self.probability = Decimal::ZERO;
        Ok(())
    }

    pub fn weighted_value(&self) -> Decimal {
        self.value * self.probability / rust_decimal::Decimal::ONE_HUNDRED
    }
}
