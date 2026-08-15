use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum JournalEntryStatus {
    Draft,
    Posted,
    Voided,
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct JournalEntry {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub journal_id: Uuid,
    pub entry_date: chrono::NaiveDate,
    #[validate(length(max = 1000))]
    pub description: Option<String>,
    pub status: JournalEntryStatus,
    pub fiscal_period_id: Option<Uuid>,
    pub lines: Vec<JournalEntryLine>,
}

impl JournalEntry {
    pub fn new(
        tenant_id: Uuid,
        journal_id: Uuid,
        entry_date: chrono::NaiveDate,
        description: Option<String>,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            tenant_id,
            journal_id,
            entry_date,
            description,
            status: JournalEntryStatus::Draft,
            fiscal_period_id: None,
            lines: Vec::new(),
        }
    }

    pub fn add_line(&mut self, line: JournalEntryLine) {
        self.lines.push(line);
    }

    pub fn is_balanced(&self) -> bool {
        let total_debit: Decimal = self.lines.iter().map(|l| l.debit).sum();
        let total_credit: Decimal = self.lines.iter().map(|l| l.credit).sum();
        total_debit == total_credit
    }

    pub fn total_debit(&self) -> Decimal {
        self.lines.iter().map(|l| l.debit).sum()
    }

    pub fn total_credit(&self) -> Decimal {
        self.lines.iter().map(|l| l.credit).sum()
    }

    pub fn post(&mut self) -> Result<(), String> {
        if !self.is_balanced() {
            return Err("Journal entry is not balanced: debits must equal credits".to_string());
        }
        if self.lines.is_empty() {
            return Err("Journal entry must have at least one line".to_string());
        }
        if self.status != JournalEntryStatus::Draft {
            return Err("Only draft entries can be posted".to_string());
        }
        self.status = JournalEntryStatus::Posted;
        Ok(())
    }

    pub fn void(&mut self) -> Result<(), String> {
        if self.status != JournalEntryStatus::Posted {
            return Err("Only posted entries can be voided".to_string());
        }
        self.status = JournalEntryStatus::Voided;
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct JournalEntryLine {
    pub id: Uuid,
    pub entry_id: Uuid,
    pub account_id: Uuid,
    pub debit: Decimal,
    pub credit: Decimal,
    #[validate(length(max = 500))]
    pub description: Option<String>,
}

impl JournalEntryLine {
    pub fn debit(entry_id: Uuid, account_id: Uuid, amount: Decimal) -> Self {
        Self {
            id: Uuid::new_v4(),
            entry_id,
            account_id,
            debit: amount,
            credit: Decimal::ZERO,
            description: None,
        }
    }

    pub fn credit(entry_id: Uuid, account_id: Uuid, amount: Decimal) -> Self {
        Self {
            id: Uuid::new_v4(),
            entry_id,
            account_id,
            debit: Decimal::ZERO,
            credit: amount,
            description: None,
        }
    }

    pub fn with_description(mut self, description: String) -> Self {
        self.description = Some(description);
        self
    }

    pub fn is_debit(&self) -> bool {
        self.debit > Decimal::ZERO
    }

    pub fn is_credit(&self) -> bool {
        self.credit > Decimal::ZERO
    }
}
