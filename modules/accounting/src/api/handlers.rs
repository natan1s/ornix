use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    Json,
};
use serde::Deserialize;
use uuid::Uuid;

use crate::application::commands::*;
use crate::application::queries::*;
use crate::application::AccountingService;
use crate::domain::*;

// ── Account Handlers ──

pub async fn create_account(
    State(_service): State<AccountingService>,
    Json(cmd): Json<CreateAccountCommand>,
) -> Result<(StatusCode, Json<Account>), StatusCode> {
    // let account = service.create_account(cmd).await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    tracing::info!("Creating account: {:?}", cmd.code);
    Err(StatusCode::NOT_IMPLEMENTED)
}

#[derive(Debug, Deserialize)]
pub struct ListAccountsParams {
    pub account_type: Option<AccountType>,
    pub is_active: Option<bool>,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
}

pub async fn list_accounts(
    State(_service): State<AccountingService>,
    Query(_params): Query<ListAccountsParams>,
) -> Result<Json<Vec<AccountQueryResult>>, StatusCode> {
    tracing::info!("Listing accounts");
    Err(StatusCode::NOT_IMPLEMENTED)
}

pub async fn get_account(
    State(_service): State<AccountingService>,
    Path(_id): Path<Uuid>,
) -> Result<Json<AccountQueryResult>, StatusCode> {
    tracing::info!("Getting account");
    Err(StatusCode::NOT_IMPLEMENTED)
}

pub async fn update_account(
    State(_service): State<AccountingService>,
    Path(_id): Path<Uuid>,
    Json(_cmd): Json<UpdateAccountCommand>,
) -> Result<Json<AccountQueryResult>, StatusCode> {
    tracing::info!("Updating account");
    Err(StatusCode::NOT_IMPLEMENTED)
}

pub async fn delete_account(
    State(_service): State<AccountingService>,
    Path(_id): Path<Uuid>,
) -> Result<StatusCode, StatusCode> {
    tracing::info!("Deleting account");
    Err(StatusCode::NOT_IMPLEMENTED)
}

// ── Journal Handlers ──

pub async fn create_journal(
    State(_service): State<AccountingService>,
    Json(_cmd): Json<CreateJournalCommand>,
) -> Result<(StatusCode, Json<Journal>), StatusCode> {
    tracing::info!("Creating journal");
    Err(StatusCode::NOT_IMPLEMENTED)
}

pub async fn list_journals(
    State(_service): State<AccountingService>,
) -> Result<Json<Vec<Journal>>, StatusCode> {
    tracing::info!("Listing journals");
    Err(StatusCode::NOT_IMPLEMENTED)
}

pub async fn get_journal(
    State(_service): State<AccountingService>,
    Path(_id): Path<Uuid>,
) -> Result<Json<Journal>, StatusCode> {
    tracing::info!("Getting journal");
    Err(StatusCode::NOT_IMPLEMENTED)
}

// ── Journal Entry Handlers ──

pub async fn create_journal_entry(
    State(_service): State<AccountingService>,
    Json(_cmd): Json<CreateJournalEntryCommand>,
) -> Result<(StatusCode, Json<JournalEntry>), StatusCode> {
    tracing::info!("Creating journal entry");
    Err(StatusCode::NOT_IMPLEMENTED)
}

pub async fn list_journal_entries(
    State(_service): State<AccountingService>,
    Query(_params): Query<ListJournalEntriesQuery>,
) -> Result<Json<Vec<JournalEntryQueryResult>>, StatusCode> {
    tracing::info!("Listing journal entries");
    Err(StatusCode::NOT_IMPLEMENTED)
}

pub async fn get_journal_entry(
    State(_service): State<AccountingService>,
    Path(_id): Path<Uuid>,
) -> Result<Json<JournalEntryQueryResult>, StatusCode> {
    tracing::info!("Getting journal entry");
    Err(StatusCode::NOT_IMPLEMENTED)
}

pub async fn post_journal_entry(
    State(_service): State<AccountingService>,
    Path(_id): Path<Uuid>,
) -> Result<Json<JournalEntryQueryResult>, StatusCode> {
    tracing::info!("Posting journal entry");
    Err(StatusCode::NOT_IMPLEMENTED)
}

pub async fn void_journal_entry(
    State(_service): State<AccountingService>,
    Path(_id): Path<Uuid>,
) -> Result<Json<JournalEntryQueryResult>, StatusCode> {
    tracing::info!("Voiding journal entry");
    Err(StatusCode::NOT_IMPLEMENTED)
}

// ── Ledger Handlers ──

pub async fn get_account_ledger(
    State(_service): State<AccountingService>,
    Path(_account_id): Path<Uuid>,
    Query(_params): Query<GetAccountLedgerQuery>,
) -> Result<Json<Vec<LedgerQueryResult>>, StatusCode> {
    tracing::info!("Getting account ledger");
    Err(StatusCode::NOT_IMPLEMENTED)
}

// ── Fiscal Period Handlers ──

pub async fn create_fiscal_period(
    State(_service): State<AccountingService>,
    Json(_cmd): Json<CreateFiscalPeriodCommand>,
) -> Result<(StatusCode, Json<FiscalPeriod>), StatusCode> {
    tracing::info!("Creating fiscal period");
    Err(StatusCode::NOT_IMPLEMENTED)
}

pub async fn list_fiscal_periods(
    State(_service): State<AccountingService>,
    Query(_params): Query<ListFiscalPeriodsQuery>,
) -> Result<Json<Vec<FiscalPeriodQueryResult>>, StatusCode> {
    tracing::info!("Listing fiscal periods");
    Err(StatusCode::NOT_IMPLEMENTED)
}

pub async fn get_fiscal_period(
    State(_service): State<AccountingService>,
    Path(_id): Path<Uuid>,
) -> Result<Json<FiscalPeriodQueryResult>, StatusCode> {
    tracing::info!("Getting fiscal period");
    Err(StatusCode::NOT_IMPLEMENTED)
}

pub async fn close_fiscal_period(
    State(_service): State<AccountingService>,
    Path(_id): Path<Uuid>,
) -> Result<Json<FiscalPeriodQueryResult>, StatusCode> {
    tracing::info!("Closing fiscal period");
    Err(StatusCode::NOT_IMPLEMENTED)
}

pub async fn lock_fiscal_period(
    State(_service): State<AccountingService>,
    Path(_id): Path<Uuid>,
) -> Result<Json<FiscalPeriodQueryResult>, StatusCode> {
    tracing::info!("Locking fiscal period");
    Err(StatusCode::NOT_IMPLEMENTED)
}

// ── Tax Rate Handlers ──

pub async fn create_tax_rate(
    State(_service): State<AccountingService>,
    Json(_cmd): Json<CreateTaxRateCommand>,
) -> Result<(StatusCode, Json<TaxRate>), StatusCode> {
    tracing::info!("Creating tax rate");
    Err(StatusCode::NOT_IMPLEMENTED)
}

pub async fn list_tax_rates(
    State(_service): State<AccountingService>,
    Query(_params): Query<ListTaxRatesQuery>,
) -> Result<Json<Vec<TaxRateQueryResult>>, StatusCode> {
    tracing::info!("Listing tax rates");
    Err(StatusCode::NOT_IMPLEMENTED)
}

pub async fn get_tax_rate(
    State(_service): State<AccountingService>,
    Path(_id): Path<Uuid>,
) -> Result<Json<TaxRateQueryResult>, StatusCode> {
    tracing::info!("Getting tax rate");
    Err(StatusCode::NOT_IMPLEMENTED)
}

pub async fn update_tax_rate(
    State(_service): State<AccountingService>,
    Path(_id): Path<Uuid>,
    Json(_cmd): Json<UpdateTaxRateCommand>,
) -> Result<Json<TaxRateQueryResult>, StatusCode> {
    tracing::info!("Updating tax rate");
    Err(StatusCode::NOT_IMPLEMENTED)
}
