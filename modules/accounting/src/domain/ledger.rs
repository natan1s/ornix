use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LedgerEntry {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub account_id: Uuid,
    pub journal_entry_id: Uuid,
    pub entry_date: chrono::NaiveDate,
    pub debit: Decimal,
    pub credit: Decimal,
    pub balance: Decimal,
    pub description: Option<String>,
}

impl LedgerEntry {
    #[allow(clippy::too_many_arguments)]
    pub fn from_journal_line(
        tenant_id: Uuid,
        account_id: Uuid,
        journal_entry_id: Uuid,
        entry_date: chrono::NaiveDate,
        debit: Decimal,
        credit: Decimal,
        running_balance: Decimal,
        description: Option<String>,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            tenant_id,
            account_id,
            journal_entry_id,
            entry_date,
            debit,
            credit,
            balance: running_balance,
            description,
        }
    }

    pub fn net_amount(&self) -> Decimal {
        self.debit - self.credit
    }
}
