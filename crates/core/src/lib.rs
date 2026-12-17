pub mod error;
pub mod finance;

pub use error::CoreError;
pub use finance::{Account, AccountKind, BalanceSnapshot};