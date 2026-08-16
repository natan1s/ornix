use crate::application::commands::*;
use crate::domain::*;
use crate::infrastructure::repositories::*;
use uuid::Uuid;

#[derive(Debug, thiserror::Error)]
pub enum HrError {
    #[error("Employee not found: {0}")]
    EmployeeNotFound(Uuid),
    #[error("Department not found: {0}")]
    DepartmentNotFound(Uuid),
    #[error("Leave request not found: {0}")]
    LeaveRequestNotFound(Uuid),
    #[error("Attendance record not found: {0}")]
    AttendanceNotFound(Uuid),
    #[error("Validation error: {0}")]
    Validation(String),
    #[error("Business rule violation: {0}")]
    BusinessRule(String),
    #[error("Database error: {0}")]
    Database(String),
}

pub type HrResult<T> = Result<T, HrError>;

#[derive(Clone)]
pub struct HrService {
    employee_repo: EmployeeRepository,
    department_repo: DepartmentRepository,
    leave_request_repo: LeaveRequestRepository,
    attendance_repo: AttendanceRepository,
}

impl HrService {
    pub fn new(
        employee_repo: EmployeeRepository,
        department_repo: DepartmentRepository,
        leave_request_repo: LeaveRequestRepository,
        attendance_repo: AttendanceRepository,
    ) -> Self {
        Self { employee_repo, department_repo, leave_request_repo, attendance_repo }
    }

    pub async fn create_employee(&self, cmd: CreateEmployeeCommand) -> HrResult<Employee> {
        let mut employee =
            Employee::new(cmd.tenant_id, cmd.first_name, cmd.last_name, cmd.hire_date);
        if let Some(user_id) = cmd.user_id {
            employee = employee.with_user(user_id);
        }
        if let Some(email) = cmd.email {
            employee = employee.with_email(email);
        }
        if let Some(phone) = cmd.phone {
            employee = employee.with_phone(phone);
        }
        if let Some(dept_id) = cmd.department_id {
            employee = employee.with_department(dept_id);
        }
        if let Some(position) = cmd.position {
            employee = employee.with_position(position);
        }
        self.employee_repo.create(&employee).await?;
        Ok(employee)
    }

    pub async fn terminate_employee(&self, cmd: TerminateEmployeeCommand) -> HrResult<Employee> {
        let mut employee = self
            .employee_repo
            .find_by_id(cmd.employee_id, cmd.tenant_id)
            .await?
            .ok_or(HrError::EmployeeNotFound(cmd.employee_id))?;
        employee.terminate(cmd.termination_date).map_err(HrError::BusinessRule)?;
        self.employee_repo.update(&employee).await?;
        Ok(employee)
    }

    pub async fn create_department(&self, cmd: CreateDepartmentCommand) -> HrResult<Department> {
        let mut department = Department::new(cmd.tenant_id, cmd.name, cmd.code);
        if let Some(parent_id) = cmd.parent_id {
            department = department.with_parent(parent_id);
        }
        if let Some(manager_id) = cmd.manager_id {
            department = department.with_manager(manager_id);
        }
        self.department_repo.create(&department).await?;
        Ok(department)
    }

    pub async fn create_leave_request(
        &self,
        cmd: CreateLeaveRequestCommand,
    ) -> HrResult<LeaveRequest> {
        let mut request = LeaveRequest::new(
            cmd.tenant_id,
            cmd.employee_id,
            cmd.leave_type,
            cmd.start_date,
            cmd.end_date,
        );
        if let Some(reason) = cmd.reason {
            request = request.with_reason(reason);
        }
        self.leave_request_repo.create(&request).await?;
        Ok(request)
    }

    pub async fn approve_leave_request(
        &self,
        cmd: ApproveLeaveRequestCommand,
    ) -> HrResult<LeaveRequest> {
        let mut request = self
            .leave_request_repo
            .find_by_id(cmd.leave_request_id, cmd.tenant_id)
            .await?
            .ok_or(HrError::LeaveRequestNotFound(cmd.leave_request_id))?;
        request.approve(cmd.approved_by).map_err(HrError::BusinessRule)?;
        self.leave_request_repo.update(&request).await?;
        Ok(request)
    }

    pub async fn reject_leave_request(
        &self,
        cmd: RejectLeaveRequestCommand,
    ) -> HrResult<LeaveRequest> {
        let mut request = self
            .leave_request_repo
            .find_by_id(cmd.leave_request_id, cmd.tenant_id)
            .await?
            .ok_or(HrError::LeaveRequestNotFound(cmd.leave_request_id))?;
        request.reject(cmd.rejected_by).map_err(HrError::BusinessRule)?;
        self.leave_request_repo.update(&request).await?;
        Ok(request)
    }

    pub async fn check_in(&self, cmd: CheckInCommand) -> HrResult<AttendanceRecord> {
        let mut record = self
            .attendance_repo
            .find_by_employee_date(cmd.tenant_id, cmd.employee_id, cmd.date)
            .await?
            .unwrap_or_else(|| AttendanceRecord::new(cmd.tenant_id, cmd.employee_id, cmd.date));
        record.check_in(cmd.check_in_time).map_err(HrError::BusinessRule)?;
        if record.id == Uuid::nil() {
            record.id = Uuid::new_v4();
            self.attendance_repo.create(&record).await?;
        } else {
            self.attendance_repo.update(&record).await?;
        }
        Ok(record)
    }

    pub async fn check_out(&self, cmd: CheckOutCommand) -> HrResult<AttendanceRecord> {
        let mut record = self
            .attendance_repo
            .find_by_employee_date(cmd.tenant_id, cmd.employee_id, cmd.date)
            .await?
            .ok_or(HrError::AttendanceNotFound(Uuid::nil()))?;
        record.check_out(cmd.check_out_time).map_err(HrError::BusinessRule)?;
        self.attendance_repo.update(&record).await?;
        Ok(record)
    }
}
