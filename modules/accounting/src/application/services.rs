use crate::application::commands::*;
use crate::application::queries::*;
use crate::domain::*;
use crate::infrastructure::repositories::*;
use uuid::Uuid;

#[derive(Debug, thiserror::Error)]
pub enum AccountingError {
    #[error("Account not found: {0}")]
    AccountNotFound(Uuid),
    #[error("Journal not found: {0}")]
    JournalNotFound(Uuid),
    #[error("Journal entry not found: {0}")]
    JournalEntryNotFound(Uuid),
    #[error("Fiscal period not found: {0}")]
    FiscalPeriodNotFound(Uuid),
    #[error("Tax rate not found: {0}")]
    TaxRateNotFound(Uuid),
    #[error("Validation error: {0}")]
    Validation(String),
    #[error("Business rule violation: {0}")]
    BusinessRule(String),
    #[error("Database error: {0}")]
    Database(String),
}

pub type AccountingResult<T> = Result<T, AccountingError>;

#[derive(Clone)]
pub struct AccountingService {
    account_repo: AccountRepository,
    #[allow(dead_code)]
    journal_repo: JournalRepository,
    journal_entry_repo: JournalEntryRepository,
    ledger_repo: LedgerRepository,
    fiscal_period_repo: FiscalPeriodRepository,
    tax_rate_repo: TaxRateRepository,
}

impl AccountingService {
    pub fn new(
        account_repo: AccountRepository,
        journal_repo: JournalRepository,
        journal_entry_repo: JournalEntryRepository,
        ledger_repo: LedgerRepository,
        fiscal_period_repo: FiscalPeriodRepository,
        tax_rate_repo: TaxRateRepository,
    ) -> Self {
        Self {
            account_repo,
            journal_repo,
            journal_entry_repo,
            ledger_repo,
            fiscal_period_repo,
            tax_rate_repo,
        }
    }

    // ── Account Operations ──

    pub async fn create_account(&self, cmd: CreateAccountCommand) -> AccountingResult<Account> {
        let mut account =
            Account::new(cmd.tenant_id, cmd.code, cmd.name, cmd.account_type, cmd.currency);
        if let Some(parent_id) = cmd.parent_id {
            account = account.with_parent(parent_id);
        }
        self.account_repo.create(&account).await?;
        Ok(account)
    }

    pub async fn update_account(&self, cmd: UpdateAccountCommand) -> AccountingResult<Account> {
        let mut account = self
            .account_repo
            .find_by_id(cmd.account_id, cmd.tenant_id)
            .await?
            .ok_or(AccountingError::AccountNotFound(cmd.account_id))?;
        if let Some(name) = cmd.name {
            account.name = name;
        }
        if let Some(account_type) = cmd.account_type {
            account.account_type = account_type;
        }
        if let Some(parent_id) = cmd.parent_id {
            account.parent_id = parent_id;
        }
        if let Some(is_active) = cmd.is_active {
            account.is_active = is_active;
        }
        self.account_repo.update(&account).await?;
        Ok(account)
    }

    pub async fn delete_account(&self, cmd: DeleteAccountCommand) -> AccountingResult<()> {
        self.account_repo.delete(cmd.account_id, cmd.tenant_id).await
    }

    pub async fn get_account(
        &self,
        query: GetAccountQuery,
    ) -> AccountingResult<AccountQueryResult> {
        let account = self
            .account_repo
            .find_by_id(query.account_id, query.tenant_id)
            .await?
            .ok_or(AccountingError::AccountNotFound(query.account_id))?;
        Ok(AccountQueryResult::from(account))
    }

    pub async fn list_accounts(
        &self,
        query: ListAccountsQuery,
    ) -> AccountingResult<Vec<AccountQueryResult>> {
        let accounts = self
            .account_repo
            .find_by_tenant(
                query.tenant_id,
                query.account_type,
                query.is_active,
                query.page,
                query.page_size,
            )
            .await?;
        Ok(accounts.into_iter().map(AccountQueryResult::from).collect())
    }

    // ── Journal Entry Operations ──

    pub async fn create_journal_entry(
        &self,
        cmd: CreateJournalEntryCommand,
    ) -> AccountingResult<JournalEntry> {
        let mut entry =
            JournalEntry::new(cmd.tenant_id, cmd.journal_id, cmd.entry_date, cmd.description);
        for line_cmd in cmd.lines {
            let line = JournalEntryLine {
                id: Uuid::new_v4(),
                entry_id: entry.id,
                account_id: line_cmd.account_id,
                debit: line_cmd.debit,
                credit: line_cmd.credit,
                description: line_cmd.description,
            };
            entry.add_line(line);
        }
        self.journal_entry_repo.create(&entry).await?;
        Ok(entry)
    }

    pub async fn post_journal_entry(
        &self,
        cmd: PostJournalEntryCommand,
    ) -> AccountingResult<JournalEntry> {
        let mut entry = self
            .journal_entry_repo
            .find_by_id(cmd.entry_id, cmd.tenant_id)
            .await?
            .ok_or(AccountingError::JournalEntryNotFound(cmd.entry_id))?;
        entry.post().map_err(AccountingError::BusinessRule)?;
        self.journal_entry_repo.update(&entry).await?;
        // Generate ledger entries
        self.ledger_repo.generate_from_entry(&entry).await?;
        Ok(entry)
    }

    pub async fn void_journal_entry(
        &self,
        cmd: VoidJournalEntryCommand,
    ) -> AccountingResult<JournalEntry> {
        let mut entry = self
            .journal_entry_repo
            .find_by_id(cmd.entry_id, cmd.tenant_id)
            .await?
            .ok_or(AccountingError::JournalEntryNotFound(cmd.entry_id))?;
        entry.void().map_err(AccountingError::BusinessRule)?;
        self.journal_entry_repo.update(&entry).await?;
        // Reverse ledger entries
        self.ledger_repo.reverse_for_entry(cmd.entry_id, cmd.tenant_id).await?;
        Ok(entry)
    }

    // ── Fiscal Period Operations ──

    pub async fn create_fiscal_period(
        &self,
        cmd: CreateFiscalPeriodCommand,
    ) -> AccountingResult<FiscalPeriod> {
        let period = FiscalPeriod::new(
            cmd.tenant_id,
            cmd.name,
            cmd.start_date,
            cmd.end_date,
            cmd.fiscal_year,
        );
        self.fiscal_period_repo.create(&period).await?;
        Ok(period)
    }

    pub async fn close_fiscal_period(
        &self,
        cmd: CloseFiscalPeriodCommand,
    ) -> AccountingResult<FiscalPeriod> {
        let mut period = self
            .fiscal_period_repo
            .find_by_id(cmd.period_id, cmd.tenant_id)
            .await?
            .ok_or(AccountingError::FiscalPeriodNotFound(cmd.period_id))?;
        period.close().map_err(AccountingError::BusinessRule)?;
        self.fiscal_period_repo.update(&period).await?;
        Ok(period)
    }

    pub async fn lock_fiscal_period(
        &self,
        cmd: LockFiscalPeriodCommand,
    ) -> AccountingResult<FiscalPeriod> {
        let mut period = self
            .fiscal_period_repo
            .find_by_id(cmd.period_id, cmd.tenant_id)
            .await?
            .ok_or(AccountingError::FiscalPeriodNotFound(cmd.period_id))?;
        period.lock().map_err(AccountingError::BusinessRule)?;
        self.fiscal_period_repo.update(&period).await?;
        Ok(period)
    }

    // ── Tax Rate Operations ──

    pub async fn create_tax_rate(&self, cmd: CreateTaxRateCommand) -> AccountingResult<TaxRate> {
        let tax_rate = TaxRate::new(cmd.tenant_id, cmd.name, cmd.rate, cmd.tax_type);
        self.tax_rate_repo.create(&tax_rate).await?;
        Ok(tax_rate)
    }

    pub async fn update_tax_rate(&self, cmd: UpdateTaxRateCommand) -> AccountingResult<TaxRate> {
        let mut tax_rate = self
            .tax_rate_repo
            .find_by_id(cmd.tax_rate_id, cmd.tenant_id)
            .await?
            .ok_or(AccountingError::TaxRateNotFound(cmd.tax_rate_id))?;
        if let Some(name) = cmd.name {
            tax_rate.name = name;
        }
        if let Some(rate) = cmd.rate {
            tax_rate.rate = rate;
        }
        if let Some(is_active) = cmd.is_active {
            tax_rate.is_active = is_active;
        }
        self.tax_rate_repo.update(&tax_rate).await?;
        Ok(tax_rate)
    }
}
