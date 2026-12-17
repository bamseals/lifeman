use chrono::NaiveDate;
use life_core::{Transaction, TransactionKind};
use rusqlite::{Connection, params};
use rust_decimal::Decimal;
use std::path::Path;
use std::str::FromStr;
use thiserror::Error;
use uuid::Uuid;

#[derive(Debug, Error)]
pub enum StorageError {
    #[error("sqlite error: {0}")]
    Sqlite(#[from] rusqlite::Error),

    #[error("data parse error: {0}")]
    Parse(String),
}

pub struct Database {
    conn: Connection,
}

impl Database {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, StorageError> {
        let conn = Connection::open(path)?;
        conn.execute_batch(
            "
            CREATE TABLE IF NOT EXISTS transactions (
                id TEXT PRIMARY KEY,
                date TEXT NOT NULL,
                amount TEXT NOT NULL,
                kind TEXT NOT NULL,
                category TEXT NOT NULL,
                description TEXT NOT NULL,
                account TEXT
            );
            ",
        )?;
        Ok(Self { conn })
    }

    pub fn insert_transaction(&self, tx: &Transaction) -> Result<(), StorageError> {
        let kind_str = match tx.kind {
            TransactionKind::Income => "income",
            TransactionKind::Expense => "expense",
            TransactionKind::Transfer => "transfer",
        };

        self.conn.execute(
            "
            INSERT INTO transactions (id, date, amount, kind, category, description, account)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
            ",
            params![
                tx.id.to_string(),
                tx.date.format("%Y-%m-%d").to_string(),
                tx.amount.to_string(),
                kind_str,
                tx.category,
                tx.description,
                tx.account,
            ],
        )?;
        Ok(())
    }

    pub fn list_transactions(&self) -> Result<Vec<Transaction>, StorageError> {
        let mut stmt = self.conn.prepare(
            "
            SELECT id, date, amount, kind, category, description, account
            FROM transactions
            ORDER BY date DESC, rowid DESC
            ",
        )?;

        let rows = stmt.query_map([], |row| {
            let id_str: String = row.get(0)?;
            let date_str: String = row.get(1)?;
            let amount_str: String = row.get(2)?;
            let kind_str: String = row.get(3)?;
            let category: String = row.get(4)?;
            let description: String = row.get(5)?;
            let account: Option<String> = row.get(6)?;

            Ok((
                id_str,
                date_str,
                amount_str,
                kind_str,
                category,
                description,
                account,
            ))
        })?;

        let mut results = Vec::new();
        for row in rows {
            let (id_str, date_str, amount_str, kind_str, category, description, account) = row?;
            let id = Uuid::parse_str(&id_str).map_err(|e| StorageError::Parse(e.to_string()))?;
            let date = NaiveDate::parse_from_str(&date_str, "%Y-%m-%d")
                .map_err(|e| StorageError::Parse(e.to_string()))?;
            let amount =
                Decimal::from_str(&amount_str).map_err(|e| StorageError::Parse(e.to_string()))?;
            let kind = match kind_str.as_str() {
                "income" => TransactionKind::Income,
                "expense" => TransactionKind::Expense,
                "transfer" => TransactionKind::Transfer,
                other => return Err(StorageError::Parse(format!("unknown kind: {other}"))),
            };

            results.push(Transaction {
                id,
                date,
                amount,
                kind,
                category,
                description,
                account,
            });
        }

        Ok(results)
    }
}