use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum JournalType {
    General,
    Sales,
    Purchase,
    Cash,
    Bank,
}

impl JournalType {
    pub fn is_special(&self) -> bool {
        !matches!(self, JournalType::General)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct Journal {
    pub id: Uuid,
    pub tenant_id: Uuid,
    #[validate(length(min = 1, max = 255))]
    pub name: String,
    #[validate(length(min = 1, max = 20))]
    pub code: String,
    pub journal_type: JournalType,
}

impl Journal {
    pub fn new(tenant_id: Uuid, name: String, code: String, journal_type: JournalType) -> Self {
        Self {
            id: Uuid::new_v4(),
            tenant_id,
            name,
            code,
            journal_type,
        }
    }
}
