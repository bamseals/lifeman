pub mod error;
pub mod finance;

pub use error::CoreError;
pub use finance::{Transaction, TransactionKind};