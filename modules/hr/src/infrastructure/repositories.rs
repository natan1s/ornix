use sqlx::PgPool;
use sqlx::Row;
use uuid::Uuid;

use crate::application::HrError;
use crate::application::HrResult;
use crate::domain::*;

fn db_err(e: sqlx::Error) -> HrError {
    HrError::Database(e.to_string())
}

fn row_to_employee(row: &sqlx::postgres::PgRow) -> Result<Employee, HrError> {
    let status_str: String = row.try_get("status").map_err(|e| HrError::Database(e.to_string()))?;
    let status =
        serde_json::from_str(&format!("\"{}\"", status_str)).unwrap_or(EmployeeStatus::Active);
    Ok(Employee {
        id: row.try_get("id").map_err(|e| HrError::Database(e.to_string()))?,
        tenant_id: row.try_get("tenant_id").map_err(|e| HrError::Database(e.to_string()))?,
        user_id: row.try_get("user_id").map_err(|e| HrError::Database(e.to_string()))?,
        first_name: row.try_get("first_name").map_err(|e| HrError::Database(e.to_string()))?,
        last_name: row.try_get("last_name").map_err(|e| HrError::Database(e.to_string()))?,
        email: row.try_get("email").map_err(|e| HrError::Database(e.to_string()))?,
        phone: row.try_get("phone").map_err(|e| HrError::Database(e.to_string()))?,
        department_id: row
            .try_get("department_id")
            .map_err(|e| HrError::Database(e.to_string()))?,
        position: row.try_get("position").map_err(|e| HrError::Database(e.to_string()))?,
        hire_date: row.try_get("hire_date").map_err(|e| HrError::Database(e.to_string()))?,
        termination_date: row
            .try_get("termination_date")
            .map_err(|e| HrError::Database(e.to_string()))?,
        status,
    })
}

fn row_to_department(row: &sqlx::postgres::PgRow) -> Result<Department, HrError> {
    Ok(Department {
        id: row.try_get("id").map_err(|e| HrError::Database(e.to_string()))?,
        tenant_id: row.try_get("tenant_id").map_err(|e| HrError::Database(e.to_string()))?,
        name: row.try_get("name").map_err(|e| HrError::Database(e.to_string()))?,
        code: row.try_get("code").map_err(|e| HrError::Database(e.to_string()))?,
        parent_id: row.try_get("parent_id").map_err(|e| HrError::Database(e.to_string()))?,
        manager_id: row.try_get("manager_id").map_err(|e| HrError::Database(e.to_string()))?,
        is_active: row.try_get("is_active").map_err(|e| HrError::Database(e.to_string()))?,
    })
}

fn row_to_leave_request(row: &sqlx::postgres::PgRow) -> Result<LeaveRequest, HrError> {
    let leave_type_str: String =
        row.try_get("leave_type").map_err(|e| HrError::Database(e.to_string()))?;
    let leave_type =
        serde_json::from_str(&format!("\"{}\"", leave_type_str)).unwrap_or(LeaveType::Annual);
    let status_str: String = row.try_get("status").map_err(|e| HrError::Database(e.to_string()))?;
    let status =
        serde_json::from_str(&format!("\"{}\"", status_str)).unwrap_or(LeaveRequestStatus::Pending);
    Ok(LeaveRequest {
        id: row.try_get("id").map_err(|e| HrError::Database(e.to_string()))?,
        tenant_id: row.try_get("tenant_id").map_err(|e| HrError::Database(e.to_string()))?,
        employee_id: row.try_get("employee_id").map_err(|e| HrError::Database(e.to_string()))?,
        leave_type,
        start_date: row.try_get("start_date").map_err(|e| HrError::Database(e.to_string()))?,
        end_date: row.try_get("end_date").map_err(|e| HrError::Database(e.to_string()))?,
        status,
        reason: row.try_get("reason").map_err(|e| HrError::Database(e.to_string()))?,
        approved_by: row.try_get("approved_by").map_err(|e| HrError::Database(e.to_string()))?,
    })
}

fn row_to_attendance(row: &sqlx::postgres::PgRow) -> Result<AttendanceRecord, HrError> {
    let status_str: String = row.try_get("status").map_err(|e| HrError::Database(e.to_string()))?;
    let status =
        serde_json::from_str(&format!("\"{}\"", status_str)).unwrap_or(AttendanceStatus::Present);
    Ok(AttendanceRecord {
        id: row.try_get("id").map_err(|e| HrError::Database(e.to_string()))?,
        tenant_id: row.try_get("tenant_id").map_err(|e| HrError::Database(e.to_string()))?,
        employee_id: row.try_get("employee_id").map_err(|e| HrError::Database(e.to_string()))?,
        date: row.try_get("date").map_err(|e| HrError::Database(e.to_string()))?,
        check_in_time: row
            .try_get("check_in_time")
            .map_err(|e| HrError::Database(e.to_string()))?,
        check_out_time: row
            .try_get("check_out_time")
            .map_err(|e| HrError::Database(e.to_string()))?,
        status,
        notes: row.try_get("notes").map_err(|e| HrError::Database(e.to_string()))?,
    })
}

#[derive(Clone)]
pub struct EmployeeRepository {
    pool: PgPool,
}

impl EmployeeRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn create(&self, employee: &Employee) -> HrResult<()> {
        sqlx::query(r#"INSERT INTO hr_employees (id, tenant_id, user_id, first_name, last_name, email, phone, department_id, position, hire_date, termination_date, status) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)"#,
        ).bind(employee.id).bind(employee.tenant_id).bind(employee.user_id)
        .bind(&employee.first_name).bind(&employee.last_name).bind(&employee.email).bind(&employee.phone)
        .bind(employee.department_id).bind(&employee.position).bind(employee.hire_date)
        .bind(employee.termination_date).bind(serde_json::to_string(&employee.status).unwrap().trim_matches('"'))
        .execute(&self.pool).await.map_err(db_err)?;
        Ok(())
    }

    pub async fn find_by_id(&self, id: Uuid, tenant_id: Uuid) -> HrResult<Option<Employee>> {
        let row = sqlx::query(r#"SELECT id, tenant_id, user_id, first_name, last_name, email, phone, department_id, position, hire_date, termination_date, status FROM hr_employees WHERE id = $1 AND tenant_id = $2"#,
        ).bind(id).bind(tenant_id).fetch_optional(&self.pool).await.map_err(db_err)?;
        row.map(|r| row_to_employee(&r)).transpose()
    }

    pub async fn update(&self, employee: &Employee) -> HrResult<()> {
        sqlx::query(r#"UPDATE hr_employees SET first_name = $3, last_name = $4, email = $5, phone = $6, department_id = $7, position = $8, termination_date = $9, status = $10 WHERE id = $1 AND tenant_id = $2"#,
        ).bind(employee.id).bind(employee.tenant_id).bind(&employee.first_name).bind(&employee.last_name)
        .bind(&employee.email).bind(&employee.phone).bind(employee.department_id).bind(&employee.position)
        .bind(employee.termination_date).bind(serde_json::to_string(&employee.status).unwrap().trim_matches('"'))
        .execute(&self.pool).await.map_err(db_err)?;
        Ok(())
    }

    pub async fn delete(&self, id: Uuid, tenant_id: Uuid) -> HrResult<()> {
        sqlx::query("DELETE FROM hr_employees WHERE id = $1 AND tenant_id = $2")
            .bind(id)
            .bind(tenant_id)
            .execute(&self.pool)
            .await
            .map_err(db_err)?;
        Ok(())
    }
}

#[derive(Clone)]
pub struct DepartmentRepository {
    pool: PgPool,
}

impl DepartmentRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn create(&self, department: &Department) -> HrResult<()> {
        sqlx::query(r#"INSERT INTO hr_departments (id, tenant_id, name, code, parent_id, manager_id, is_active) VALUES ($1, $2, $3, $4, $5, $6, $7)"#,
        ).bind(department.id).bind(department.tenant_id).bind(&department.name).bind(&department.code)
        .bind(department.parent_id).bind(department.manager_id).bind(department.is_active)
        .execute(&self.pool).await.map_err(db_err)?;
        Ok(())
    }

    pub async fn find_by_id(&self, id: Uuid, tenant_id: Uuid) -> HrResult<Option<Department>> {
        let row = sqlx::query(r#"SELECT id, tenant_id, name, code, parent_id, manager_id, is_active FROM hr_departments WHERE id = $1 AND tenant_id = $2"#,
        ).bind(id).bind(tenant_id).fetch_optional(&self.pool).await.map_err(db_err)?;
        row.map(|r| row_to_department(&r)).transpose()
    }

    pub async fn update(&self, department: &Department) -> HrResult<()> {
        sqlx::query(r#"UPDATE hr_departments SET name = $3, manager_id = $4, is_active = $5 WHERE id = $1 AND tenant_id = $2"#,
        ).bind(department.id).bind(department.tenant_id).bind(&department.name).bind(department.manager_id).bind(department.is_active)
        .execute(&self.pool).await.map_err(db_err)?;
        Ok(())
    }
}

#[derive(Clone)]
pub struct LeaveRequestRepository {
    pool: PgPool,
}

impl LeaveRequestRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn create(&self, request: &LeaveRequest) -> HrResult<()> {
        sqlx::query(r#"INSERT INTO hr_leave_requests (id, tenant_id, employee_id, leave_type, start_date, end_date, status, reason, approved_by) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)"#,
        ).bind(request.id).bind(request.tenant_id).bind(request.employee_id)
        .bind(serde_json::to_string(&request.leave_type).unwrap().trim_matches('"')).bind(request.start_date).bind(request.end_date)
        .bind(serde_json::to_string(&request.status).unwrap().trim_matches('"')).bind(&request.reason).bind(request.approved_by)
        .execute(&self.pool).await.map_err(db_err)?;
        Ok(())
    }

    pub async fn find_by_id(&self, id: Uuid, tenant_id: Uuid) -> HrResult<Option<LeaveRequest>> {
        let row = sqlx::query(r#"SELECT id, tenant_id, employee_id, leave_type, start_date, end_date, status, reason, approved_by FROM hr_leave_requests WHERE id = $1 AND tenant_id = $2"#,
        ).bind(id).bind(tenant_id).fetch_optional(&self.pool).await.map_err(db_err)?;
        row.map(|r| row_to_leave_request(&r)).transpose()
    }

    pub async fn update(&self, request: &LeaveRequest) -> HrResult<()> {
        sqlx::query(r#"UPDATE hr_leave_requests SET status = $3, approved_by = $4 WHERE id = $1 AND tenant_id = $2"#,
        ).bind(request.id).bind(request.tenant_id).bind(serde_json::to_string(&request.status).unwrap().trim_matches('"')).bind(request.approved_by)
        .execute(&self.pool).await.map_err(db_err)?;
        Ok(())
    }
}

#[derive(Clone)]
pub struct AttendanceRepository {
    pool: PgPool,
}

impl AttendanceRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn create(&self, record: &AttendanceRecord) -> HrResult<()> {
        sqlx::query(r#"INSERT INTO hr_attendance (id, tenant_id, employee_id, date, check_in_time, check_out_time, status, notes) VALUES ($1, $2, $3, $4, $5, $6, $7, $8)"#,
        ).bind(record.id).bind(record.tenant_id).bind(record.employee_id)
        .bind(record.date).bind(record.check_in_time).bind(record.check_out_time)
        .bind(serde_json::to_string(&record.status).unwrap().trim_matches('"')).bind(&record.notes)
        .execute(&self.pool).await.map_err(db_err)?;
        Ok(())
    }

    pub async fn find_by_employee_date(
        &self,
        tenant_id: Uuid,
        employee_id: Uuid,
        date: chrono::NaiveDate,
    ) -> HrResult<Option<AttendanceRecord>> {
        let row = sqlx::query(r#"SELECT id, tenant_id, employee_id, date, check_in_time, check_out_time, status, notes FROM hr_attendance WHERE tenant_id = $1 AND employee_id = $2 AND date = $3"#,
        ).bind(tenant_id).bind(employee_id).bind(date).fetch_optional(&self.pool).await.map_err(db_err)?;
        row.map(|r| row_to_attendance(&r)).transpose()
    }

    pub async fn update(&self, record: &AttendanceRecord) -> HrResult<()> {
        sqlx::query(r#"UPDATE hr_attendance SET check_in_time = $3, check_out_time = $4, status = $5, notes = $6 WHERE id = $1 AND tenant_id = $2"#,
        ).bind(record.id).bind(record.tenant_id).bind(record.check_in_time).bind(record.check_out_time)
        .bind(serde_json::to_string(&record.status).unwrap().trim_matches('"')).bind(&record.notes)
        .execute(&self.pool).await.map_err(db_err)?;
        Ok(())
    }
}
