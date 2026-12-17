use crate::error::CoreError;
use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TransactionKind {
    Income,
    Expense,
    Transfer,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Transaction {
    pub id: Uuid,
    pub date: NaiveDate,
    pub amount: Decimal,
    pub kind: TransactionKind,
    pub category: String,
    pub description: String,
    pub account: Option<String>,
}

impl Transaction {
    pub fn new(
        date: NaiveDate,
        amount: Decimal,
        kind: TransactionKind,
        category: impl Into<String>,
        description: impl Into<String>,
    ) -> Result<Self, CoreError> {
        if amount.is_zero() {
            return Err(CoreError::InvalidAmount("amount cannot be zero".into()));
        }

        let category = category.into().trim().to_string();
        if category.is_empty() {
            return Err(CoreError::MissingField { field: "category" });
        }

        Ok(Self {
            id: Uuid::new_v4(),
            date,
            amount: amount.abs(),
            kind,
            category,
            description: description.into().trim().to_string(),
            account: None,
        })
    }
}