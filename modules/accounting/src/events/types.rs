use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::domain::*;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccountCreated {
    pub account_id: Uuid,
    pub tenant_id: Uuid,
    pub code: String,
    pub name: String,
    pub account_type: AccountType,
    pub currency: String,
    pub occurred_at: DateTime<Utc>,
}

impl AccountCreated {
    pub fn new(account: &Account) -> Self {
        Self {
            account_id: account.id,
            tenant_id: account.tenant_id,
            code: account.code.clone(),
            name: account.name.clone(),
            account_type: account.account_type.clone(),
            currency: account.currency.clone(),
            occurred_at: Utc::now(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JournalEntryPosted {
    pub entry_id: Uuid,
    pub tenant_id: Uuid,
    pub journal_id: Uuid,
    pub total_debit: Decimal,
    pub total_credit: Decimal,
    pub occurred_at: DateTime<Utc>,
}

impl JournalEntryPosted {
    pub fn new(entry: &JournalEntry) -> Self {
        Self {
            entry_id: entry.id,
            tenant_id: entry.tenant_id,
            journal_id: entry.journal_id,
            total_debit: entry.total_debit(),
            total_credit: entry.total_credit(),
            occurred_at: Utc::now(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JournalEntryVoided {
    pub entry_id: Uuid,
    pub tenant_id: Uuid,
    pub occurred_at: DateTime<Utc>,
}

impl JournalEntryVoided {
    pub fn new(entry: &JournalEntry) -> Self {
        Self {
            entry_id: entry.id,
            tenant_id: entry.tenant_id,
            occurred_at: Utc::now(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LedgerUpdated {
    pub account_id: Uuid,
    pub tenant_id: Uuid,
    pub journal_entry_id: Uuid,
    pub occurred_at: DateTime<Utc>,
}

impl LedgerUpdated {
    pub fn new(account_id: Uuid, tenant_id: Uuid, journal_entry_id: Uuid) -> Self {
        Self {
            account_id,
            tenant_id,
            journal_entry_id,
            occurred_at: Utc::now(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FiscalPeriodClosed {
    pub period_id: Uuid,
    pub tenant_id: Uuid,
    pub fiscal_year: String,
    pub occurred_at: DateTime<Utc>,
}

impl FiscalPeriodClosed {
    pub fn new(period: &FiscalPeriod) -> Self {
        Self {
            period_id: period.id,
            tenant_id: period.tenant_id,
            fiscal_year: period.fiscal_year.clone(),
            occurred_at: Utc::now(),
        }
    }
}
