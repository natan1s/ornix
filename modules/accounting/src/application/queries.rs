use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::domain::*;

// ── Account Queries ──

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetAccountQuery {
    pub account_id: Uuid,
    pub tenant_id: Uuid,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListAccountsQuery {
    pub tenant_id: Uuid,
    pub account_type: Option<AccountType>,
    pub is_active: Option<bool>,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccountQueryResult {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub account_type: AccountType,
    pub parent_id: Option<Uuid>,
    pub is_active: bool,
    pub balance: Decimal,
    pub currency: String,
}

impl From<Account> for AccountQueryResult {
    fn from(a: Account) -> Self {
        Self {
            id: a.id,
            code: a.code,
            name: a.name,
            account_type: a.account_type,
            parent_id: a.parent_id,
            is_active: a.is_active,
            balance: a.balance,
            currency: a.currency,
        }
    }
}

// ── Journal Entry Queries ──

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetJournalEntryQuery {
    pub entry_id: Uuid,
    pub tenant_id: Uuid,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListJournalEntriesQuery {
    pub tenant_id: Uuid,
    pub journal_id: Option<Uuid>,
    pub status: Option<JournalEntryStatus>,
    pub from_date: Option<NaiveDate>,
    pub to_date: Option<NaiveDate>,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JournalEntryQueryResult {
    pub id: Uuid,
    pub journal_id: Uuid,
    pub entry_date: NaiveDate,
    pub description: Option<String>,
    pub status: JournalEntryStatus,
    pub total_debit: Decimal,
    pub total_credit: Decimal,
}

// ── Ledger Queries ──

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetAccountLedgerQuery {
    pub tenant_id: Uuid,
    pub account_id: Uuid,
    pub from_date: Option<NaiveDate>,
    pub to_date: Option<NaiveDate>,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LedgerQueryResult {
    pub id: Uuid,
    pub account_id: Uuid,
    pub journal_entry_id: Uuid,
    pub entry_date: NaiveDate,
    pub debit: Decimal,
    pub credit: Decimal,
    pub balance: Decimal,
    pub description: Option<String>,
}

// ── Fiscal Period Queries ──

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetFiscalPeriodQuery {
    pub period_id: Uuid,
    pub tenant_id: Uuid,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListFiscalPeriodsQuery {
    pub tenant_id: Uuid,
    pub fiscal_year: Option<String>,
    pub status: Option<FiscalPeriodStatus>,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FiscalPeriodQueryResult {
    pub id: Uuid,
    pub name: String,
    pub start_date: NaiveDate,
    pub end_date: NaiveDate,
    pub status: FiscalPeriodStatus,
    pub fiscal_year: String,
}

// ── Tax Rate Queries ──

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetTaxRateQuery {
    pub tax_rate_id: Uuid,
    pub tenant_id: Uuid,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListTaxRatesQuery {
    pub tenant_id: Uuid,
    pub tax_type: Option<TaxType>,
    pub is_active: Option<bool>,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaxRateQueryResult {
    pub id: Uuid,
    pub name: String,
    pub rate: Decimal,
    pub tax_type: TaxType,
    pub is_active: bool,
}
