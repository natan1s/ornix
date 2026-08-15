use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

use crate::domain::*;

// ── Employee Commands ──

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct CreateEmployeeCommand {
    pub tenant_id: Uuid,
    pub user_id: Option<Uuid>,
    #[validate(length(min = 1, max = 100))]
    pub first_name: String,
    #[validate(length(min = 1, max = 100))]
    pub last_name: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub department_id: Option<Uuid>,
    pub position: Option<String>,
    pub hire_date: NaiveDate,
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct UpdateEmployeeCommand {
    pub employee_id: Uuid,
    pub tenant_id: Uuid,
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub department_id: Option<Option<Uuid>>,
    pub position: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TerminateEmployeeCommand {
    pub employee_id: Uuid,
    pub tenant_id: Uuid,
    pub termination_date: NaiveDate,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlaceOnLeaveCommand {
    pub employee_id: Uuid,
    pub tenant_id: Uuid,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReinstateFromLeaveCommand {
    pub employee_id: Uuid,
    pub tenant_id: Uuid,
}

// ── Department Commands ──

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct CreateDepartmentCommand {
    pub tenant_id: Uuid,
    #[validate(length(min = 1, max = 255))]
    pub name: String,
    #[validate(length(min = 1, max = 20))]
    pub code: String,
    pub parent_id: Option<Uuid>,
    pub manager_id: Option<Uuid>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct UpdateDepartmentCommand {
    pub department_id: Uuid,
    pub tenant_id: Uuid,
    pub name: Option<String>,
    pub manager_id: Option<Option<Uuid>>,
    pub is_active: Option<bool>,
}

// ── Leave Request Commands ──

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateLeaveRequestCommand {
    pub tenant_id: Uuid,
    pub employee_id: Uuid,
    pub leave_type: LeaveType,
    pub start_date: NaiveDate,
    pub end_date: NaiveDate,
    pub reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApproveLeaveRequestCommand {
    pub leave_request_id: Uuid,
    pub tenant_id: Uuid,
    pub approved_by: Uuid,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RejectLeaveRequestCommand {
    pub leave_request_id: Uuid,
    pub tenant_id: Uuid,
    pub rejected_by: Uuid,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CancelLeaveRequestCommand {
    pub leave_request_id: Uuid,
    pub tenant_id: Uuid,
}

// ── Attendance Commands ──

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CheckInCommand {
    pub tenant_id: Uuid,
    pub employee_id: Uuid,
    pub date: NaiveDate,
    pub check_in_time: chrono::NaiveTime,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CheckOutCommand {
    pub tenant_id: Uuid,
    pub employee_id: Uuid,
    pub date: NaiveDate,
    pub check_out_time: chrono::NaiveTime,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarkAttendanceCommand {
    pub tenant_id: Uuid,
    pub employee_id: Uuid,
    pub date: NaiveDate,
    pub status: AttendanceStatus,
    pub notes: Option<String>,
}
