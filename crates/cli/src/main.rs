use chrono::NaiveDate;
use life_core::{Account, AccountKind, BalanceSnapshot};
use life_storage::Database;
use rust_decimal_macros::dec;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let db = Database::open("dev_life.sqlite")?;

    let checking = Account::new(
        "Primary Checking",
        AccountKind::Cash,
        Some("Local Credit Union".to_string()),
    )?;
    db.insert_account(&checking)?;

    let snap = BalanceSnapshot::new(
        checking.id,
        NaiveDate::from_ymd_opt(2026, 12, 1).unwrap(),
        dec!(5420.75),
    );
    db.upsert_snapshot(&snap)?;

    let history = db.list_snapshots_for_account(checking.id)?;
    println!("Snapshots for {}: {history:#?}", checking.name);

    Ok(())
}