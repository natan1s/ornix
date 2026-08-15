use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AttendanceStatus {
    Present,
    Absent,
    HalfDay,
    Late,
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct AttendanceRecord {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub employee_id: Uuid,
    pub date: chrono::NaiveDate,
    pub check_in_time: Option<chrono::NaiveTime>,
    pub check_out_time: Option<chrono::NaiveTime>,
    pub status: AttendanceStatus,
    pub notes: Option<String>,
}

impl AttendanceRecord {
    pub fn new(
        tenant_id: Uuid,
        employee_id: Uuid,
        date: chrono::NaiveDate,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            tenant_id,
            employee_id,
            date,
            check_in_time: None,
            check_out_time: None,
            status: AttendanceStatus::Absent,
            notes: None,
        }
    }

    pub fn check_in(&mut self, time: chrono::NaiveTime) -> Result<(), String> {
        if self.check_in_time.is_some() {
            return Err("Already checked in".to_string());
        }
        self.check_in_time = Some(time);
        self.status = AttendanceStatus::Present;
        Ok(())
    }

    pub fn check_out(&mut self, time: chrono::NaiveTime) -> Result<(), String> {
        if self.check_in_time.is_none() {
            return Err("Must check in before checking out".to_string());
        }
        if self.check_out_time.is_some() {
            return Err("Already checked out".to_string());
        }
        self.check_out_time = Some(time);
        Ok(())
    }

    pub fn mark_late(&mut self) -> Result<(), String> {
        if self.status != AttendanceStatus::Present {
            return Err("Can only mark present records as late".to_string());
        }
        self.status = AttendanceStatus::Late;
        Ok(())
    }

    pub fn mark_half_day(&mut self) -> Result<(), String> {
        self.status = AttendanceStatus::HalfDay;
        Ok(())
    }

    pub fn with_notes(mut self, notes: String) -> Self {
        self.notes = Some(notes);
        self
    }

    pub fn working_hours(&self) -> Option<chrono::Duration> {
        match (self.check_in_time, self.check_out_time) {
            (Some(check_in), Some(check_out)) => {
                let check_in_dt = chrono::NaiveDateTime::new(self.date, check_in);
                let check_out_dt = chrono::NaiveDateTime::new(self.date, check_out);
                Some(check_out_dt - check_in_dt)
            }
            _ => None,
        }
    }
}
