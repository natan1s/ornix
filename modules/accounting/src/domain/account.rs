use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AccountType {
    Asset,
    Liability,
    Equity,
    Revenue,
    Expense,
}

impl AccountType {
    pub fn is_debit_nature(&self) -> bool {
        matches!(self, AccountType::Asset | AccountType::Expense)
    }

    pub fn is_credit_nature(&self) -> bool {
        matches!(self, AccountType::Liability | AccountType::Equity | AccountType::Revenue)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct Account {
    pub id: Uuid,
    pub tenant_id: Uuid,
    #[validate(length(min = 1, max = 20))]
    pub code: String,
    #[validate(length(min = 1, max = 255))]
    pub name: String,
    pub account_type: AccountType,
    pub parent_id: Option<Uuid>,
    pub is_active: bool,
    pub balance: rust_decimal::Decimal,
    pub currency: String,
}

impl Account {
    pub fn new(
        tenant_id: Uuid,
        code: String,
        name: String,
        account_type: AccountType,
        currency: String,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            tenant_id,
            code,
            name,
            account_type,
            parent_id: None,
            is_active: true,
            balance: rust_decimal::Decimal::ZERO,
            currency,
        }
    }

    pub fn with_parent(mut self, parent_id: Uuid) -> Self {
        self.parent_id = Some(parent_id);
        self
    }

    pub fn deactivate(&mut self) {
        self.is_active = false;
    }

    pub fn activate(&mut self) {
        self.is_active = true;
    }

    pub fn is_root(&self) -> bool {
        self.parent_id.is_none()
    }
}
