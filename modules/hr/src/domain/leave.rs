use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum LeaveType {
    Annual,
    Sick,
    Maternity,
    Paternity,
    Unpaid,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum LeaveRequestStatus {
    Pending,
    Approved,
    Rejected,
    Cancelled,
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct LeaveRequest {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub employee_id: Uuid,
    pub leave_type: LeaveType,
    pub start_date: chrono::NaiveDate,
    pub end_date: chrono::NaiveDate,
    pub status: LeaveRequestStatus,
    #[validate(length(max = 1000))]
    pub reason: Option<String>,
    pub approved_by: Option<Uuid>,
}

impl LeaveRequest {
    pub fn new(
        tenant_id: Uuid,
        employee_id: Uuid,
        leave_type: LeaveType,
        start_date: chrono::NaiveDate,
        end_date: chrono::NaiveDate,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            tenant_id,
            employee_id,
            leave_type,
            start_date,
            end_date,
            status: LeaveRequestStatus::Pending,
            reason: None,
            approved_by: None,
        }
    }

    pub fn with_reason(mut self, reason: String) -> Self {
        self.reason = Some(reason);
        self
    }

    pub fn duration_days(&self) -> i64 {
        (self.end_date - self.start_date).num_days() + 1
    }

    pub fn approve(&mut self, approved_by: Uuid) -> Result<(), String> {
        if self.status != LeaveRequestStatus::Pending {
            return Err("Only pending leave requests can be approved".to_string());
        }
        self.status = LeaveRequestStatus::Approved;
        self.approved_by = Some(approved_by);
        Ok(())
    }

    pub fn reject(&mut self, approved_by: Uuid) -> Result<(), String> {
        if self.status != LeaveRequestStatus::Pending {
            return Err("Only pending leave requests can be rejected".to_string());
        }
        self.status = LeaveRequestStatus::Rejected;
        self.approved_by = Some(approved_by);
        Ok(())
    }

    pub fn cancel(&mut self) -> Result<(), String> {
        if matches!(self.status, LeaveRequestStatus::Cancelled) {
            return Err("Leave request is already cancelled".to_string());
        }
        self.status = LeaveRequestStatus::Cancelled;
        Ok(())
    }
}
