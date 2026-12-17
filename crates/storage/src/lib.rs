use chrono::NaiveDate;
use life_core::{Account, AccountKind, BalanceSnapshot};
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
            PRAGMA foreign_keys = ON;

            CREATE TABLE IF NOT EXISTS accounts (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                kind TEXT NOT NULL,
                institution TEXT
            );

            CREATE TABLE IF NOT EXISTS balance_snapshots (
                id TEXT PRIMARY KEY,
                account_id TEXT NOT NULL,
                as_of TEXT NOT NULL,
                balance TEXT NOT NULL,
                FOREIGN KEY (account_id) REFERENCES accounts(id) ON DELETE CASCADE,
                UNIQUE (account_id, as_of)
            );
            ",
        )?;
        Ok(Self { conn })
    }

    pub fn insert_account(&self, account: &Account) -> Result<(), StorageError> {
        let kind_str = match account.kind {
            AccountKind::Cash => "cash",
            AccountKind::Investment => "investment",
            AccountKind::Retirement => "retirement",
        };

        self.conn.execute(
            "
            INSERT INTO accounts (id, name, kind, institution)
            VALUES (?1, ?2, ?3, ?4)
            ",
            params![
                account.id.to_string(),
                account.name,
                kind_str,
                account.institution,
            ],
        )?;
        Ok(())
    }

    pub fn upsert_snapshot(&self, snapshot: &BalanceSnapshot) -> Result<(), StorageError> {
        self.conn.execute(
            "
            INSERT INTO balance_snapshots (id, account_id, as_of, balance)
            VALUES (?1, ?2, ?3, ?4)
            ON CONFLICT(account_id, as_of) DO UPDATE SET
                balance = excluded.balance
            ",
            params![
                snapshot.id.to_string(),
                snapshot.account_id.to_string(),
                snapshot.as_of.format("%Y-%m-%d").to_string(),
                snapshot.balance.to_string(),
            ],
        )?;
        Ok(())
    }

    pub fn list_snapshots_for_account(
        &self,
        account_id: Uuid,
    ) -> Result<Vec<BalanceSnapshot>, StorageError> {
        let mut stmt = self.conn.prepare(
            "
            SELECT id, account_id, as_of, balance
            FROM balance_snapshots
            WHERE account_id = ?1
            ORDER BY as_of ASC
            ",
        )?;

        let rows = stmt.query_map([account_id.to_string()], |row| {
            let id_str: String = row.get(0)?;
            let acc_id_str: String = row.get(1)?;
            let as_of_str: String = row.get(2)?;
            let balance_str: String = row.get(3)?;
            Ok((id_str, acc_id_str, as_of_str, balance_str))
        })?;

        let mut snapshots = Vec::new();
        for row in rows {
            let (id_str, acc_id_str, as_of_str, balance_str) = row?;
            let id = Uuid::parse_str(&id_str).map_err(|e| StorageError::Parse(e.to_string()))?;
            let parsed_acc_id =
                Uuid::parse_str(&acc_id_str).map_err(|e| StorageError::Parse(e.to_string()))?;
            let as_of = NaiveDate::parse_from_str(&as_of_str, "%Y-%m-%d")
                .map_err(|e| StorageError::Parse(e.to_string()))?;
            let balance =
                Decimal::from_str(&balance_str).map_err(|e| StorageError::Parse(e.to_string()))?;

            snapshots.push(BalanceSnapshot {
                id,
                account_id: parsed_acc_id,
                as_of,
                balance,
            });
        }

        Ok(snapshots)
    }
}