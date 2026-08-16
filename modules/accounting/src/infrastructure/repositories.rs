use chrono::NaiveDate;
use sqlx::PgPool;
use sqlx::Row;
use uuid::Uuid;

use crate::application::AccountingError;
use crate::application::AccountingResult;
use crate::domain::*;

fn db_err(e: sqlx::Error) -> AccountingError {
    AccountingError::Database(e.to_string())
}

fn row_to_account(row: &sqlx::postgres::PgRow) -> Result<Account, AccountingError> {
    let account_type_str: String =
        row.try_get("account_type").map_err(|e| AccountingError::Database(e.to_string()))?;
    let account_type = serde_json::from_str(&format!("\"{}\"", account_type_str))
        .unwrap_or(AccountType::Asset);
    Ok(Account {
        id: row.try_get("id").map_err(|e| AccountingError::Database(e.to_string()))?,
        tenant_id: row
            .try_get("tenant_id")
            .map_err(|e| AccountingError::Database(e.to_string()))?,
        code: row.try_get("code").map_err(|e| AccountingError::Database(e.to_string()))?,
        name: row.try_get("name").map_err(|e| AccountingError::Database(e.to_string()))?,
        account_type,
        parent_id: row
            .try_get("parent_id")
            .map_err(|e| AccountingError::Database(e.to_string()))?,
        is_active: row
            .try_get("is_active")
            .map_err(|e| AccountingError::Database(e.to_string()))?,
        balance: row.try_get("balance").map_err(|e| AccountingError::Database(e.to_string()))?,
        currency: row.try_get("currency").map_err(|e| AccountingError::Database(e.to_string()))?,
    })
}

fn row_to_journal(row: &sqlx::postgres::PgRow) -> Result<Journal, AccountingError> {
    let journal_type_str: String =
        row.try_get("journal_type").map_err(|e| AccountingError::Database(e.to_string()))?;
    let journal_type = serde_json::from_str(&format!("\"{}\"", journal_type_str))
        .unwrap_or(JournalType::General);
    Ok(Journal {
        id: row.try_get("id").map_err(|e| AccountingError::Database(e.to_string()))?,
        tenant_id: row
            .try_get("tenant_id")
            .map_err(|e| AccountingError::Database(e.to_string()))?,
        name: row.try_get("name").map_err(|e| AccountingError::Database(e.to_string()))?,
        code: row.try_get("code").map_err(|e| AccountingError::Database(e.to_string()))?,
        journal_type,
    })
}

fn row_to_journal_entry(row: &sqlx::postgres::PgRow) -> Result<JournalEntry, AccountingError> {
    let status_str: String =
        row.try_get("status").map_err(|e| AccountingError::Database(e.to_string()))?;
    let status = serde_json::from_str(&format!("\"{}\"", status_str))
        .unwrap_or(JournalEntryStatus::Draft);
    Ok(JournalEntry {
        id: row.try_get("id").map_err(|e| AccountingError::Database(e.to_string()))?,
        tenant_id: row
            .try_get("tenant_id")
            .map_err(|e| AccountingError::Database(e.to_string()))?,
        journal_id: row
            .try_get("journal_id")
            .map_err(|e| AccountingError::Database(e.to_string()))?,
        entry_date: row
            .try_get("entry_date")
            .map_err(|e| AccountingError::Database(e.to_string()))?,
        description: row
            .try_get("description")
            .map_err(|e| AccountingError::Database(e.to_string()))?,
        status,
        fiscal_period_id: row
            .try_get("fiscal_period_id")
            .map_err(|e| AccountingError::Database(e.to_string()))?,
        lines: Vec::new(),
    })
}

fn row_to_journal_entry_line(
    row: &sqlx::postgres::PgRow,
) -> Result<JournalEntryLine, AccountingError> {
    Ok(JournalEntryLine {
        id: row.try_get("id").map_err(|e| AccountingError::Database(e.to_string()))?,
        entry_id: row.try_get("entry_id").map_err(|e| AccountingError::Database(e.to_string()))?,
        account_id: row
            .try_get("account_id")
            .map_err(|e| AccountingError::Database(e.to_string()))?,
        debit: row.try_get("debit").map_err(|e| AccountingError::Database(e.to_string()))?,
        credit: row.try_get("credit").map_err(|e| AccountingError::Database(e.to_string()))?,
        description: row
            .try_get("description")
            .map_err(|e| AccountingError::Database(e.to_string()))?,
    })
}

fn row_to_ledger_entry(row: &sqlx::postgres::PgRow) -> Result<LedgerEntry, AccountingError> {
    Ok(LedgerEntry {
        id: row.try_get("id").map_err(|e| AccountingError::Database(e.to_string()))?,
        tenant_id: row
            .try_get("tenant_id")
            .map_err(|e| AccountingError::Database(e.to_string()))?,
        account_id: row
            .try_get("account_id")
            .map_err(|e| AccountingError::Database(e.to_string()))?,
        journal_entry_id: row
            .try_get("journal_entry_id")
            .map_err(|e| AccountingError::Database(e.to_string()))?,
        entry_date: row
            .try_get("entry_date")
            .map_err(|e| AccountingError::Database(e.to_string()))?,
        debit: row.try_get("debit").map_err(|e| AccountingError::Database(e.to_string()))?,
        credit: row.try_get("credit").map_err(|e| AccountingError::Database(e.to_string()))?,
        balance: row.try_get("balance").map_err(|e| AccountingError::Database(e.to_string()))?,
        description: row
            .try_get("description")
            .map_err(|e| AccountingError::Database(e.to_string()))?,
    })
}

fn row_to_fiscal_period(row: &sqlx::postgres::PgRow) -> Result<FiscalPeriod, AccountingError> {
    let status_str: String =
        row.try_get("status").map_err(|e| AccountingError::Database(e.to_string()))?;
    let status = serde_json::from_str(&format!("\"{}\"", status_str))
        .unwrap_or(FiscalPeriodStatus::Open);
    Ok(FiscalPeriod {
        id: row.try_get("id").map_err(|e| AccountingError::Database(e.to_string()))?,
        tenant_id: row
            .try_get("tenant_id")
            .map_err(|e| AccountingError::Database(e.to_string()))?,
        name: row.try_get("name").map_err(|e| AccountingError::Database(e.to_string()))?,
        start_date: row
            .try_get("start_date")
            .map_err(|e| AccountingError::Database(e.to_string()))?,
        end_date: row.try_get("end_date").map_err(|e| AccountingError::Database(e.to_string()))?,
        status,
        fiscal_year: row
            .try_get("fiscal_year")
            .map_err(|e| AccountingError::Database(e.to_string()))?,
    })
}

fn row_to_tax_rate(row: &sqlx::postgres::PgRow) -> Result<TaxRate, AccountingError> {
    let tax_type_str: String =
        row.try_get("tax_type").map_err(|e| AccountingError::Database(e.to_string()))?;
    let tax_type =
        serde_json::from_str(&format!("\"{}\"", tax_type_str)).unwrap_or(TaxType::Vat);
    Ok(TaxRate {
        id: row.try_get("id").map_err(|e| AccountingError::Database(e.to_string()))?,
        tenant_id: row
            .try_get("tenant_id")
            .map_err(|e| AccountingError::Database(e.to_string()))?,
        name: row.try_get("name").map_err(|e| AccountingError::Database(e.to_string()))?,
        rate: row.try_get("rate").map_err(|e| AccountingError::Database(e.to_string()))?,
        tax_type,
        is_active: row
            .try_get("is_active")
            .map_err(|e| AccountingError::Database(e.to_string()))?,
    })
}

// ── Account Repository ──

#[derive(Clone)]
pub struct AccountRepository {
    pool: PgPool,
}

impl AccountRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn create(&self, account: &Account) -> AccountingResult<()> {
        sqlx::query(
            r#"
            INSERT INTO accounting_accounts (id, tenant_id, code, name, account_type, parent_id, is_active, balance, currency)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
            "#,
        )
        .bind(account.id)
        .bind(account.tenant_id)
        .bind(&account.code)
        .bind(&account.name)
        .bind(serde_json::to_string(&account.account_type).unwrap().trim_matches('"'))
        .bind(account.parent_id)
        .bind(account.is_active)
        .bind(account.balance)
        .bind(&account.currency)
        .execute(&self.pool)
        .await
        .map_err(db_err)?;
        Ok(())
    }

    pub async fn find_by_id(&self, id: Uuid, tenant_id: Uuid) -> AccountingResult<Option<Account>> {
        let row = sqlx::query(
            r#"SELECT id, tenant_id, code, name, account_type, parent_id, is_active, balance, currency
               FROM accounting_accounts WHERE id = $1 AND tenant_id = $2"#,
        )
        .bind(id)
        .bind(tenant_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(db_err)?;
        row.map(|r| row_to_account(&r)).transpose()
    }

    pub async fn update(&self, account: &Account) -> AccountingResult<()> {
        sqlx::query(
            r#"
            UPDATE accounting_accounts
            SET name = $3, account_type = $4, parent_id = $5, is_active = $6, balance = $7
            WHERE id = $1 AND tenant_id = $2
            "#,
        )
        .bind(account.id)
        .bind(account.tenant_id)
        .bind(&account.name)
        .bind(serde_json::to_string(&account.account_type).unwrap().trim_matches('"'))
        .bind(account.parent_id)
        .bind(account.is_active)
        .bind(account.balance)
        .execute(&self.pool)
        .await
        .map_err(db_err)?;
        Ok(())
    }

    pub async fn delete(&self, id: Uuid, tenant_id: Uuid) -> AccountingResult<()> {
        sqlx::query("DELETE FROM accounting_accounts WHERE id = $1 AND tenant_id = $2")
            .bind(id)
            .bind(tenant_id)
            .execute(&self.pool)
            .await
            .map_err(db_err)?;
        Ok(())
    }

    pub async fn find_by_tenant(
        &self,
        tenant_id: Uuid,
        account_type: Option<AccountType>,
        is_active: Option<bool>,
        page: Option<u32>,
        page_size: Option<u32>,
    ) -> AccountingResult<Vec<Account>> {
        let limit = page_size.unwrap_or(50) as i64;
        let offset = (page.unwrap_or(0) * page_size.unwrap_or(50)) as i64;
        let rows = sqlx::query(
            r#"SELECT id, tenant_id, code, name, account_type, parent_id, is_active, balance, currency
               FROM accounting_accounts
               WHERE tenant_id = $1 AND ($2::text IS NULL OR account_type = $2) AND ($3::bool IS NULL OR is_active = $3)
               ORDER BY code LIMIT $4 OFFSET $5"#,
        )
        .bind(tenant_id)
        .bind(account_type.map(|at| serde_json::to_string(&at).unwrap().trim_matches('"').to_string()))
        .bind(is_active)
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await
        .map_err(db_err)?;
        rows.iter().map(row_to_account).collect()
    }
}

// ── Journal Repository ──

#[derive(Clone)]
pub struct JournalRepository {
    pool: PgPool,
}

impl JournalRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn create(&self, journal: &Journal) -> AccountingResult<()> {
        sqlx::query(
            r#"INSERT INTO accounting_journals (id, tenant_id, name, code, journal_type)
            VALUES ($1, $2, $3, $4, $5)"#,
        )
        .bind(journal.id)
        .bind(journal.tenant_id)
        .bind(&journal.name)
        .bind(&journal.code)
        .bind(serde_json::to_string(&journal.journal_type).unwrap().trim_matches('"'))
        .execute(&self.pool)
        .await
        .map_err(db_err)?;
        Ok(())
    }

    pub async fn find_by_id(&self, id: Uuid, tenant_id: Uuid) -> AccountingResult<Option<Journal>> {
        let row = sqlx::query(
            r#"SELECT id, tenant_id, name, code, journal_type
               FROM accounting_journals WHERE id = $1 AND tenant_id = $2"#,
        )
        .bind(id)
        .bind(tenant_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(db_err)?;
        row.map(|r| row_to_journal(&r)).transpose()
    }
}

// ── Journal Entry Repository ──

#[derive(Clone)]
pub struct JournalEntryRepository {
    pool: PgPool,
}

impl JournalEntryRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn create(&self, entry: &JournalEntry) -> AccountingResult<()> {
        sqlx::query(
            r#"INSERT INTO accounting_journal_entries (id, tenant_id, journal_id, entry_date, description, status, fiscal_period_id)
            VALUES ($1, $2, $3, $4, $5, $6, $7)"#,
        )
        .bind(entry.id)
        .bind(entry.tenant_id)
        .bind(entry.journal_id)
        .bind(entry.entry_date)
        .bind(&entry.description)
        .bind(serde_json::to_string(&entry.status).unwrap().trim_matches('"'))
        .bind(entry.fiscal_period_id)
        .execute(&self.pool)
        .await
        .map_err(db_err)?;
        for line in &entry.lines {
            sqlx::query(
                r#"INSERT INTO accounting_journal_entry_lines (id, entry_id, account_id, debit, credit, description)
                VALUES ($1, $2, $3, $4, $5, $6)"#,
            )
            .bind(line.id)
            .bind(line.entry_id)
            .bind(line.account_id)
            .bind(line.debit)
            .bind(line.credit)
            .bind(&line.description)
            .execute(&self.pool)
            .await
            .map_err(db_err)?;
        }
        Ok(())
    }

    pub async fn find_by_id(
        &self,
        id: Uuid,
        tenant_id: Uuid,
    ) -> AccountingResult<Option<JournalEntry>> {
        let row = sqlx::query(
            r#"SELECT id, tenant_id, journal_id, entry_date, description, status, fiscal_period_id
               FROM accounting_journal_entries WHERE id = $1 AND tenant_id = $2"#,
        )
        .bind(id)
        .bind(tenant_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(db_err)?;
        match row {
            Some(r) => {
                let mut entry = row_to_journal_entry(&r)?;
                let line_rows = sqlx::query(
                    r#"SELECT id, entry_id, account_id, debit, credit, description
                       FROM accounting_journal_entry_lines WHERE entry_id = $1"#,
                )
                .bind(id)
                .fetch_all(&self.pool)
                .await
                .map_err(db_err)?;
                entry.lines = line_rows
                    .iter()
                    .map(row_to_journal_entry_line)
                    .collect::<Result<Vec<_>, _>>()?;
                Ok(Some(entry))
            },
            None => Ok(None),
        }
    }

    pub async fn update(&self, entry: &JournalEntry) -> AccountingResult<()> {
        sqlx::query(
            r#"UPDATE accounting_journal_entries SET status = $3 WHERE id = $1 AND tenant_id = $2"#,
        )
        .bind(entry.id)
        .bind(entry.tenant_id)
        .bind(serde_json::to_string(&entry.status).unwrap().trim_matches('"'))
        .execute(&self.pool)
        .await
        .map_err(db_err)?;
        Ok(())
    }
}

// ── Ledger Repository ──

#[derive(Clone)]
pub struct LedgerRepository {
    pool: PgPool,
}

impl LedgerRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn generate_from_entry(&self, entry: &JournalEntry) -> AccountingResult<()> {
        for line in &entry.lines {
            let running_balance = rust_decimal::Decimal::ZERO;
            let ledger_entry = LedgerEntry::from_journal_line(
                entry.tenant_id,
                line.account_id,
                entry.id,
                entry.entry_date,
                line.debit,
                line.credit,
                running_balance,
                line.description.clone(),
            );
            sqlx::query(
                r#"INSERT INTO accounting_ledger_entries (id, tenant_id, account_id, journal_entry_id, entry_date, debit, credit, balance, description)
                VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)"#,
            )
            .bind(ledger_entry.id)
            .bind(ledger_entry.tenant_id)
            .bind(ledger_entry.account_id)
            .bind(ledger_entry.journal_entry_id)
            .bind(ledger_entry.entry_date)
            .bind(ledger_entry.debit)
            .bind(ledger_entry.credit)
            .bind(ledger_entry.balance)
            .bind(&ledger_entry.description)
            .execute(&self.pool)
            .await
            .map_err(db_err)?;
        }
        Ok(())
    }

    pub async fn reverse_for_entry(&self, entry_id: Uuid, tenant_id: Uuid) -> AccountingResult<()> {
        sqlx::query(
            "DELETE FROM accounting_ledger_entries WHERE journal_entry_id = $1 AND tenant_id = $2",
        )
        .bind(entry_id)
        .bind(tenant_id)
        .execute(&self.pool)
        .await
        .map_err(db_err)?;
        Ok(())
    }

    pub async fn find_by_account(
        &self,
        tenant_id: Uuid,
        account_id: Uuid,
        from_date: Option<NaiveDate>,
        to_date: Option<NaiveDate>,
        page: Option<u32>,
        page_size: Option<u32>,
    ) -> AccountingResult<Vec<LedgerEntry>> {
        let limit = page_size.unwrap_or(50) as i64;
        let offset = (page.unwrap_or(0) * page_size.unwrap_or(50)) as i64;
        let rows = sqlx::query(
            r#"SELECT id, tenant_id, account_id, journal_entry_id, entry_date, debit, credit, balance, description
               FROM accounting_ledger_entries
               WHERE tenant_id = $1 AND account_id = $2
               AND ($3::date IS NULL OR entry_date >= $3)
               AND ($4::date IS NULL OR entry_date <= $4)
               ORDER BY entry_date, id
               LIMIT $5 OFFSET $6"#,
        )
        .bind(tenant_id)
        .bind(account_id)
        .bind(from_date)
        .bind(to_date)
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await
        .map_err(db_err)?;
        rows.iter().map(row_to_ledger_entry).collect()
    }
}

// ── Fiscal Period Repository ──

#[derive(Clone)]
pub struct FiscalPeriodRepository {
    pool: PgPool,
}

impl FiscalPeriodRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn create(&self, period: &FiscalPeriod) -> AccountingResult<()> {
        sqlx::query(
            r#"INSERT INTO accounting_fiscal_periods (id, tenant_id, name, start_date, end_date, status, fiscal_year)
            VALUES ($1, $2, $3, $4, $5, $6, $7)"#,
        )
        .bind(period.id)
        .bind(period.tenant_id)
        .bind(&period.name)
        .bind(period.start_date)
        .bind(period.end_date)
        .bind(serde_json::to_string(&period.status).unwrap().trim_matches('"'))
        .bind(&period.fiscal_year)
        .execute(&self.pool)
        .await
        .map_err(db_err)?;
        Ok(())
    }

    pub async fn find_by_id(
        &self,
        id: Uuid,
        tenant_id: Uuid,
    ) -> AccountingResult<Option<FiscalPeriod>> {
        let row = sqlx::query(
            r#"SELECT id, tenant_id, name, start_date, end_date, status, fiscal_year
               FROM accounting_fiscal_periods WHERE id = $1 AND tenant_id = $2"#,
        )
        .bind(id)
        .bind(tenant_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(db_err)?;
        row.map(|r| row_to_fiscal_period(&r)).transpose()
    }

    pub async fn update(&self, period: &FiscalPeriod) -> AccountingResult<()> {
        sqlx::query(
            r#"UPDATE accounting_fiscal_periods SET status = $3 WHERE id = $1 AND tenant_id = $2"#,
        )
        .bind(period.id)
        .bind(period.tenant_id)
        .bind(serde_json::to_string(&period.status).unwrap().trim_matches('"'))
        .execute(&self.pool)
        .await
        .map_err(db_err)?;
        Ok(())
    }

    pub async fn find_by_tenant(
        &self,
        tenant_id: Uuid,
        fiscal_year: Option<String>,
        status: Option<FiscalPeriodStatus>,
    ) -> AccountingResult<Vec<FiscalPeriod>> {
        let rows = sqlx::query(
            r#"SELECT id, tenant_id, name, start_date, end_date, status, fiscal_year
               FROM accounting_fiscal_periods
               WHERE tenant_id = $1 AND ($2::text IS NULL OR fiscal_year = $2) AND ($3::text IS NULL OR status = $3)
               ORDER BY start_date"#,
        )
        .bind(tenant_id)
        .bind(fiscal_year)
        .bind(status.map(|s| serde_json::to_string(&s).unwrap().trim_matches('"').to_string()))
        .fetch_all(&self.pool)
        .await
        .map_err(db_err)?;
        rows.iter().map(row_to_fiscal_period).collect()
    }
}

// ── Tax Rate Repository ──

#[derive(Clone)]
pub struct TaxRateRepository {
    pool: PgPool,
}

impl TaxRateRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn create(&self, tax_rate: &TaxRate) -> AccountingResult<()> {
        sqlx::query(
            r#"INSERT INTO accounting_tax_rates (id, tenant_id, name, rate, tax_type, is_active)
            VALUES ($1, $2, $3, $4, $5, $6)"#,
        )
        .bind(tax_rate.id)
        .bind(tax_rate.tenant_id)
        .bind(&tax_rate.name)
        .bind(tax_rate.rate)
        .bind(serde_json::to_string(&tax_rate.tax_type).unwrap().trim_matches('"'))
        .bind(tax_rate.is_active)
        .execute(&self.pool)
        .await
        .map_err(db_err)?;
        Ok(())
    }

    pub async fn find_by_id(&self, id: Uuid, tenant_id: Uuid) -> AccountingResult<Option<TaxRate>> {
        let row = sqlx::query(
            r#"SELECT id, tenant_id, name, rate, tax_type, is_active
               FROM accounting_tax_rates WHERE id = $1 AND tenant_id = $2"#,
        )
        .bind(id)
        .bind(tenant_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(db_err)?;
        row.map(|r| row_to_tax_rate(&r)).transpose()
    }

    pub async fn update(&self, tax_rate: &TaxRate) -> AccountingResult<()> {
        sqlx::query(
            r#"UPDATE accounting_tax_rates SET name = $3, rate = $4, is_active = $5 WHERE id = $1 AND tenant_id = $2"#,
        )
        .bind(tax_rate.id)
        .bind(tax_rate.tenant_id)
        .bind(&tax_rate.name)
        .bind(tax_rate.rate)
        .bind(tax_rate.is_active)
        .execute(&self.pool)
        .await
        .map_err(db_err)?;
        Ok(())
    }

    pub async fn find_by_tenant(
        &self,
        tenant_id: Uuid,
        tax_type: Option<TaxType>,
        is_active: Option<bool>,
    ) -> AccountingResult<Vec<TaxRate>> {
        let rows = sqlx::query(
            r#"SELECT id, tenant_id, name, rate, tax_type, is_active
               FROM accounting_tax_rates
               WHERE tenant_id = $1 AND ($2::text IS NULL OR tax_type = $2) AND ($3::bool IS NULL OR is_active = $3)
               ORDER BY name"#,
        )
        .bind(tenant_id)
        .bind(tax_type.map(|tt| serde_json::to_string(&tt).unwrap().trim_matches('"').to_string()))
        .bind(is_active)
        .fetch_all(&self.pool)
        .await
        .map_err(db_err)?;
        rows.iter().map(row_to_tax_rate).collect()
    }
}
