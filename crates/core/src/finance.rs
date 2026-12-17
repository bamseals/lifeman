use crate::error::CoreError;
use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AccountKind {
    Cash,
    Investment,
    Retirement,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Account {
    pub id: Uuid,
    pub name: String,
    pub kind: AccountKind,
    pub institution: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BalanceSnapshot {
    pub id: Uuid,
    pub account_id: Uuid,
    pub as_of: NaiveDate,
    pub balance: Decimal,
}

impl Account {
    pub fn new(
        name: impl Into<String>,
        kind: AccountKind,
        institution: Option<String>,
    ) -> Result<Self, CoreError> {
        let name = name.into().trim().to_string();
        if name.is_empty() {
            return Err(CoreError::MissingField { field: "name" });
        }

        let institution = institution.and_then(|inst| {
            let trimmed = inst.trim().to_string();
            if trimmed.is_empty() {
                None
            } else {
                Some(trimmed)
            }
        });

        Ok(Self {
            id: Uuid::new_v4(),
            name,
            kind,
            institution,
        })
    }
}

impl BalanceSnapshot {
    pub fn new(account_id: Uuid, as_of: NaiveDate, balance: Decimal) -> Self {
        Self {
            id: Uuid::new_v4(),
            account_id,
            as_of,
            balance,
        }
    }
}