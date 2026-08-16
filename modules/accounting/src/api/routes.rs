use axum::{
    routing::{delete, get, post, put},
    Router,
};

use super::handlers;

use crate::application::AccountingService;

pub fn router() -> Router<AccountingService> {
    Router::new()
        // Accounts
        .route("/accounts", post(handlers::create_account))
        .route("/accounts", get(handlers::list_accounts))
        .route("/accounts/:id", get(handlers::get_account))
        .route("/accounts/:id", put(handlers::update_account))
        .route("/accounts/:id", delete(handlers::delete_account))
        // Journals
        .route("/journals", post(handlers::create_journal))
        .route("/journals", get(handlers::list_journals))
        .route("/journals/:id", get(handlers::get_journal))
        // Journal Entries
        .route("/journal-entries", post(handlers::create_journal_entry))
        .route("/journal-entries", get(handlers::list_journal_entries))
        .route("/journal-entries/:id", get(handlers::get_journal_entry))
        .route("/journal-entries/:id/post", post(handlers::post_journal_entry))
        .route("/journal-entries/:id/void", post(handlers::void_journal_entry))
        // Ledger
        .route("/ledger/:account_id", get(handlers::get_account_ledger))
        // Fiscal Periods
        .route("/fiscal-periods", post(handlers::create_fiscal_period))
        .route("/fiscal-periods", get(handlers::list_fiscal_periods))
        .route("/fiscal-periods/:id", get(handlers::get_fiscal_period))
        .route("/fiscal-periods/:id/close", post(handlers::close_fiscal_period))
        .route("/fiscal-periods/:id/lock", post(handlers::lock_fiscal_period))
        // Tax Rates
        .route("/tax-rates", post(handlers::create_tax_rate))
        .route("/tax-rates", get(handlers::list_tax_rates))
        .route("/tax-rates/:id", get(handlers::get_tax_rate))
        .route("/tax-rates/:id", put(handlers::update_tax_rate))
}
