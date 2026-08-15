use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ActivityType {
    Call,
    Email,
    Meeting,
    Note,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ActivityStatus {
    Planned,
    Completed,
    Cancelled,
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct Activity {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub contact_id: Option<Uuid>,
    pub opportunity_id: Option<Uuid>,
    pub activity_type: ActivityType,
    #[validate(length(min = 1, max = 255))]
    pub subject: String,
    pub description: Option<String>,
    pub due_date: Option<NaiveDate>,
    pub status: ActivityStatus,
    pub assigned_to: Option<Uuid>,
}

impl Activity {
    pub fn new(
        tenant_id: Uuid,
        activity_type: ActivityType,
        subject: String,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            tenant_id,
            contact_id: None,
            opportunity_id: None,
            activity_type,
            subject,
            description: None,
            due_date: None,
            status: ActivityStatus::Planned,
            assigned_to: None,
        }
    }

    pub fn for_contact(mut self, contact_id: Uuid) -> Self {
        self.contact_id = Some(contact_id);
        self
    }

    pub fn for_opportunity(mut self, opportunity_id: Uuid) -> Self {
        self.opportunity_id = Some(opportunity_id);
        self
    }

    pub fn with_description(mut self, description: String) -> Self {
        self.description = Some(description);
        self
    }

    pub fn with_due_date(mut self, due_date: NaiveDate) -> Self {
        self.due_date = Some(due_date);
        self
    }

    pub fn assign_to(mut self, user_id: Uuid) -> Self {
        self.assigned_to = Some(user_id);
        self
    }

    pub fn complete(&mut self) -> Result<(), String> {
        if self.status != ActivityStatus::Planned {
            return Err("Only planned activities can be completed".to_string());
        }
        self.status = ActivityStatus::Completed;
        Ok(())
    }

    pub fn cancel(&mut self) -> Result<(), String> {
        if self.status != ActivityStatus::Planned {
            return Err("Only planned activities can be cancelled".to_string());
        }
        self.status = ActivityStatus::Cancelled;
        Ok(())
    }

    pub fn is_overdue(&self) -> bool {
        self.due_date.map_or(false, |d| {
            chrono::Local::now().date_naive() > d && self.status == ActivityStatus::Planned
        })
    }
}
