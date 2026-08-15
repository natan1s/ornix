use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::domain::*;

// ── Employee Queries ──

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetEmployeeQuery {
    pub employee_id: Uuid,
    pub tenant_id: Uuid,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListEmployeesQuery {
    pub tenant_id: Uuid,
    pub department_id: Option<Uuid>,
    pub status: Option<EmployeeStatus>,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmployeeQueryResult {
    pub id: Uuid,
    pub full_name: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub department_id: Option<Uuid>,
    pub position: Option<String>,
    pub hire_date: chrono::NaiveDate,
    pub status: EmployeeStatus,
}

impl From<Employee> for EmployeeQueryResult {
    fn from(e: Employee) -> Self {
        Self {
            id: e.id,
            full_name: e.full_name(),
            email: e.email,
            phone: e.phone,
            department_id: e.department_id,
            position: e.position,
            hire_date: e.hire_date,
            status: e.status,
        }
    }
}

// ── Department Queries ──

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetDepartmentQuery {
    pub department_id: Uuid,
    pub tenant_id: Uuid,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListDepartmentsQuery {
    pub tenant_id: Uuid,
    pub is_active: Option<bool>,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
}

// ── Leave Request Queries ──

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetLeaveRequestQuery {
    pub leave_request_id: Uuid,
    pub tenant_id: Uuid,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListLeaveRequestsQuery {
    pub tenant_id: Uuid,
    pub employee_id: Option<Uuid>,
    pub status: Option<LeaveRequestStatus>,
    pub leave_type: Option<LeaveType>,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
}

// ── Attendance Queries ──

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListAttendanceQuery {
    pub tenant_id: Uuid,
    pub employee_id: Option<Uuid>,
    pub from_date: Option<chrono::NaiveDate>,
    pub to_date: Option<chrono::NaiveDate>,
    pub status: Option<AttendanceStatus>,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AttendanceQueryResult {
    pub id: Uuid,
    pub employee_id: Uuid,
    pub date: chrono::NaiveDate,
    pub check_in_time: Option<chrono::NaiveTime>,
    pub check_out_time: Option<chrono::NaiveTime>,
    pub status: AttendanceStatus,
    pub working_hours: Option<f64>,
    pub notes: Option<String>,
}
