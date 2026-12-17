use chrono::NaiveDate;
use life_core::{Transaction, TransactionKind};
use life_storage::Database;
use rust_decimal_macros::dec;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let db = Database::open("dev_life.sqlite")?;

    let tx = Transaction::new(
        NaiveDate::from_ymd_opt(2026, 12, 16).unwrap(),
        dec!(42.50),
        TransactionKind::Expense,
        "Groceries",
        "Weekly market run",
    )?;

    db.insert_transaction(&tx)?;
    let all = db.list_transactions()?;
    println!("Stored transactions: {all:#?}");

    Ok(())
}
