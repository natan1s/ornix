use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum EmployeeStatus {
    Active,
    OnLeave,
    Terminated,
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct Employee {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub user_id: Option<Uuid>,
    #[validate(length(min = 1, max = 100))]
    pub first_name: String,
    #[validate(length(min = 1, max = 100))]
    pub last_name: String,
    #[validate(email)]
    pub email: Option<String>,
    pub phone: Option<String>,
    pub department_id: Option<Uuid>,
    pub position: Option<String>,
    pub hire_date: chrono::NaiveDate,
    pub termination_date: Option<chrono::NaiveDate>,
    pub status: EmployeeStatus,
}

impl Employee {
    pub fn new(
        tenant_id: Uuid,
        first_name: String,
        last_name: String,
        hire_date: chrono::NaiveDate,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            tenant_id,
            user_id: None,
            first_name,
            last_name,
            email: None,
            phone: None,
            department_id: None,
            position: None,
            hire_date,
            termination_date: None,
            status: EmployeeStatus::Active,
        }
    }

    pub fn full_name(&self) -> String {
        format!("{} {}", self.first_name, self.last_name)
    }

    pub fn with_user(mut self, user_id: Uuid) -> Self {
        self.user_id = Some(user_id);
        self
    }

    pub fn with_email(mut self, email: String) -> Self {
        self.email = Some(email);
        self
    }

    pub fn with_phone(mut self, phone: String) -> Self {
        self.phone = Some(phone);
        self
    }

    pub fn with_department(mut self, department_id: Uuid) -> Self {
        self.department_id = Some(department_id);
        self
    }

    pub fn with_position(mut self, position: String) -> Self {
        self.position = Some(position);
        self
    }

    pub fn place_on_leave(&mut self) -> Result<(), String> {
        if self.status != EmployeeStatus::Active {
            return Err("Only active employees can be placed on leave".to_string());
        }
        self.status = EmployeeStatus::OnLeave;
        Ok(())
    }

    pub fn reinstate_from_leave(&mut self) -> Result<(), String> {
        if self.status != EmployeeStatus::OnLeave {
            return Err("Only employees on leave can be reinstated".to_string());
        }
        self.status = EmployeeStatus::Active;
        Ok(())
    }

    pub fn terminate(&mut self, termination_date: chrono::NaiveDate) -> Result<(), String> {
        if self.status == EmployeeStatus::Terminated {
            return Err("Employee is already terminated".to_string());
        }
        self.termination_date = Some(termination_date);
        self.status = EmployeeStatus::Terminated;
        Ok(())
    }

    pub fn tenure_days(&self) -> Option<i64> {
        let end = self.termination_date
            .unwrap_or(chrono::Local::now().date_naive());
        (end - self.hire_date).num_days().into()
    }

    pub fn is_active(&self) -> bool {
        self.status == EmployeeStatus::Active
    }
}
