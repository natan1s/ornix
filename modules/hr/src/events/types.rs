use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::domain::*;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmployeeCreated {
    pub employee_id: Uuid,
    pub tenant_id: Uuid,
    pub full_name: String,
    pub department_id: Option<Uuid>,
    pub position: Option<String>,
    pub hire_date: chrono::NaiveDate,
    pub occurred_at: DateTime<Utc>,
}

impl EmployeeCreated {
    pub fn new(employee: &Employee) -> Self {
        Self {
            employee_id: employee.id,
            tenant_id: employee.tenant_id,
            full_name: employee.full_name(),
            department_id: employee.department_id,
            position: employee.position.clone(),
            hire_date: employee.hire_date,
            occurred_at: Utc::now(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LeaveRequested {
    pub leave_request_id: Uuid,
    pub tenant_id: Uuid,
    pub employee_id: Uuid,
    pub leave_type: LeaveType,
    pub start_date: chrono::NaiveDate,
    pub end_date: chrono::NaiveDate,
    pub duration_days: i64,
    pub occurred_at: DateTime<Utc>,
}

impl LeaveRequested {
    pub fn new(request: &LeaveRequest) -> Self {
        Self {
            leave_request_id: request.id,
            tenant_id: request.tenant_id,
            employee_id: request.employee_id,
            leave_type: request.leave_type.clone(),
            start_date: request.start_date,
            end_date: request.end_date,
            duration_days: request.duration_days(),
            occurred_at: Utc::now(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LeaveApproved {
    pub leave_request_id: Uuid,
    pub tenant_id: Uuid,
    pub employee_id: Uuid,
    pub approved_by: Uuid,
    pub occurred_at: DateTime<Utc>,
}

impl LeaveApproved {
    pub fn new(request: &LeaveRequest) -> Self {
        Self {
            leave_request_id: request.id,
            tenant_id: request.tenant_id,
            employee_id: request.employee_id,
            approved_by: request.approved_by.unwrap_or(Uuid::nil()),
            occurred_at: Utc::now(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AttendanceRecorded {
    pub attendance_id: Uuid,
    pub tenant_id: Uuid,
    pub employee_id: Uuid,
    pub date: chrono::NaiveDate,
    pub status: AttendanceStatus,
    pub occurred_at: DateTime<Utc>,
}

impl AttendanceRecorded {
    pub fn new(record: &AttendanceRecord) -> Self {
        Self {
            attendance_id: record.id,
            tenant_id: record.tenant_id,
            employee_id: record.employee_id,
            date: record.date,
            status: record.status.clone(),
            occurred_at: Utc::now(),
        }
    }
}
