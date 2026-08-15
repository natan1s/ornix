use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

use crate::domain::*;

// ── Account Commands ──

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct CreateAccountCommand {
    pub tenant_id: Uuid,
    #[validate(length(min = 1, max = 20))]
    pub code: String,
    #[validate(length(min = 1, max = 255))]
    pub name: String,
    pub account_type: AccountType,
    pub parent_id: Option<Uuid>,
    pub currency: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct UpdateAccountCommand {
    pub account_id: Uuid,
    pub tenant_id: Uuid,
    #[validate(length(min = 1, max = 255))]
    pub name: Option<String>,
    pub account_type: Option<AccountType>,
    pub parent_id: Option<Option<Uuid>>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeleteAccountCommand {
    pub account_id: Uuid,
    pub tenant_id: Uuid,
}

// ── Journal Commands ──

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct CreateJournalCommand {
    pub tenant_id: Uuid,
    #[validate(length(min = 1, max = 255))]
    pub name: String,
    #[validate(length(min = 1, max = 20))]
    pub code: String,
    pub journal_type: JournalType,
}

// ── Journal Entry Commands ──

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct CreateJournalEntryCommand {
    pub tenant_id: Uuid,
    pub journal_id: Uuid,
    pub entry_date: NaiveDate,
    #[validate(length(max = 1000))]
    pub description: Option<String>,
    pub lines: Vec<CreateJournalEntryLineCommand>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateJournalEntryLineCommand {
    pub account_id: Uuid,
    pub debit: Decimal,
    pub credit: Decimal,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PostJournalEntryCommand {
    pub entry_id: Uuid,
    pub tenant_id: Uuid,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VoidJournalEntryCommand {
    pub entry_id: Uuid,
    pub tenant_id: Uuid,
}

// ── Fiscal Period Commands ──

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct CreateFiscalPeriodCommand {
    pub tenant_id: Uuid,
    #[validate(length(min = 1, max = 255))]
    pub name: String,
    pub start_date: NaiveDate,
    pub end_date: NaiveDate,
    #[validate(length(min = 1, max = 10))]
    pub fiscal_year: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CloseFiscalPeriodCommand {
    pub period_id: Uuid,
    pub tenant_id: Uuid,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LockFiscalPeriodCommand {
    pub period_id: Uuid,
    pub tenant_id: Uuid,
}

// ── Tax Rate Commands ──

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct CreateTaxRateCommand {
    pub tenant_id: Uuid,
    #[validate(length(min = 1, max = 255))]
    pub name: String,
    pub rate: Decimal,
    pub tax_type: TaxType,
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct UpdateTaxRateCommand {
    pub tax_rate_id: Uuid,
    pub tenant_id: Uuid,
    pub name: Option<String>,
    pub rate: Option<Decimal>,
    pub is_active: Option<bool>,
}
